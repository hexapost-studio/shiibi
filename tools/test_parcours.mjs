// Test de bout en bout du parcours « créer son personnage », partie navigateur :
// ouvre l'atelier (docs/atelier.html) dans Chrome, dépose les trois planches d'exemple,
// attend l'aperçu animé puis télécharge le .zip, comme le ferait un utilisateur.
//
//   npm install --no-save puppeteer-core
//   node tools/test_parcours.mjs <dossier de sortie>      → <dossier>/testeur.zip
//
// La suite (déposer le .zip, choisir le perso, ouvrir shiibi) est faite par la CI,
// avec les commandes de chaque système (.github/workflows/release.yml).
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import puppeteer from "puppeteer-core";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "docs");
const out = path.resolve(process.argv[2] || "dist/parcours");
fs.mkdirSync(out, { recursive: true });

const chrome = [
  process.env.CHROME_PATH,
  "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
  "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "/usr/bin/chromium-browser",
].find((p) => p && fs.existsSync(p));
if (!chrome) throw new Error("Chrome introuvable (variable CHROME_PATH)");

// petit serveur local : l'atelier lit site/atelier/emotes.png avec fetch, impossible en file://
const types = { ".html": "text/html", ".png": "image/png", ".jpg": "image/jpeg", ".js": "text/javascript", ".css": "text/css" };
const server = http.createServer((req, res) => {
  const p = path.join(root, decodeURIComponent(new URL(req.url, "http://x").pathname));
  if (!p.startsWith(root) || !fs.existsSync(p) || fs.statSync(p).isDirectory()) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": types[path.extname(p)] || "application/octet-stream" });
  fs.createReadStream(p).pipe(res);
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const url = `http://127.0.0.1:${server.address().port}/atelier.html`;

const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ["--no-sandbox"] });
try {
  const page = await browser.newPage();
  page.on("pageerror", (e) => console.error("erreur de page :", e.message));
  const cdp = await page.createCDPSession();
  await cdp.send("Browser.setDownloadBehavior", { behavior: "allow", downloadPath: out, eventsEnabled: true });
  await page.goto(url, { waitUntil: "networkidle0" });
  await page.type("#nom", "Testeur");

  // planches d'exemple de l'atelier (Kaze), une par case de dépôt
  const planches = ["B1-marche", "B2-chute", "B3-assise"].map((n) => path.join(root, "site", "atelier", `kaze-${n}.jpg`));
  const inputs = await page.$$("#drops input[type=file]");
  if (inputs.length < planches.length) throw new Error(`${inputs.length} cases de dépôt, ${planches.length} attendues`);
  for (let i = 0; i < planches.length; i++) {
    const inp = (await page.$$("#drops input[type=file]"))[i]; // la liste est redessinée après chaque dépôt
    await inp.uploadFile(planches[i]);
    // découpage fini : des poses trouvées, ou une erreur
    await page.waitForFunction((n) => {
      const s = Object.values(window.__atelier.sheets);
      return s.length >= n && s.every((x) => x.error || x.poses.length);
    }, { timeout: 120000 }, i + 1);
  }
  const etat = await page.evaluate(() => Object.entries(window.__atelier.sheets).map(([k, s]) => [k, s.error, s.poses.length]));
  for (const [k, err, n] of etat) {
    if (err) throw new Error(`planche ${k} refusée : ${err}`);
    console.log(`planche ${k} : ${n} poses`);
  }
  await page.waitForFunction(() => !document.querySelector("#dl").disabled, { timeout: 60000 });
  const rapport = await page.$$eval("#report li", (els) => els.map((e) => e.textContent));
  console.log("rapport de l'atelier :\n  " + rapport.join("\n  "));
  if (rapport.some((l) => /absent/.test(l) && /^(Assis|Marche|Attente)/.test(l))) throw new Error("états de base manquants");
  await page.screenshot({ path: path.join(out, "atelier.png"), fullPage: false });

  const zip = path.join(out, "testeur.zip");
  await page.click("#dl");
  for (let t = 0; t < 300 && !fs.existsSync(zip); t++) await new Promise((r) => setTimeout(r, 100));
  if (!fs.existsSync(zip)) throw new Error("le .zip n'a pas été téléchargé");
  await new Promise((r) => setTimeout(r, 500));
  const n = fs.statSync(zip).size;
  if (n < 10000) throw new Error(`.zip trop petit (${n} octets)`);
  console.log(`zip : ${zip} (${Math.round(n / 1024)} Ko)`);
} finally {
  await browser.close();
  server.close();
}
