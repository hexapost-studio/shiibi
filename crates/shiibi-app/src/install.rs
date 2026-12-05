//! Personnages déposés en `.zip` (par exemple téléchargés depuis l'atelier en ligne) dans le
//! dossier des personnages de l'utilisateur : chaque archive est décompressée dans un dossier
//! du même nom, au démarrage. L'archive est gardée (rien n'est jamais supprimé) ; elle n'est
//! redécompressée que si elle est plus récente que son dossier.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Taille maximale décompressée d'une archive (protège contre les archives piégées).
const MAX_TOTAL: u64 = 64 * 1024 * 1024;

/// Décompresse toutes les archives `.zip` de `dir`. Renvoie les dossiers créés ou mis à jour.
pub fn unpack_zips(dir: &Path) -> Vec<PathBuf> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()).map(|x| x.eq_ignore_ascii_case("zip")) != Some(true) {
            continue;
        }
        let Some(stem) = p.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
        // « kaze (1).zip » d'un navigateur → dossier « kaze-1 »
        let id: String = stem
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_string();
        if id.is_empty() {
            continue;
        }
        let dest = dir.join(&id);
        if is_newer(&dest.join("template.toml"), &p) {
            continue;
        }
        match unpack(&p, &dest) {
            Ok(()) => out.push(dest),
            Err(e) => eprintln!("shiibi : {} : archive ignorée ({e})", p.display()),
        }
    }
    out
}

/// `a` existe et n'est pas plus ancien que `b`.
fn is_newer(a: &Path, b: &Path) -> bool {
    let m = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    matches!((m(a), m(b)), (Some(x), Some(y)) if x >= y)
}

fn unpack(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let f = fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    // chemins sûrs uniquement (pas de « .. », pas de chemin absolu)
    let mut names: Vec<(usize, PathBuf)> = Vec::new();
    for i in 0..z.len() {
        let e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        if let Some(n) = e.enclosed_name() {
            names.push((i, n));
        }
    }
    // l'archive peut contenir un dossier racine (« kaze/template.toml ») ou non
    let tpl = names
        .iter()
        .map(|(_, n)| n)
        .filter(|n| n.file_name().and_then(|f| f.to_str()) == Some("template.toml"))
        .min_by_key(|n| n.components().count())
        .ok_or("pas de template.toml dedans")?;
    let root = tpl.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut total = 0u64;
    for (i, n) in names {
        let Ok(rel) = n.strip_prefix(&root) else { continue };
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        total += e.size();
        if total > MAX_TOTAL {
            return Err("archive trop grosse".into());
        }
        let target = dest.join(rel);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut buf = Vec::with_capacity(e.size() as usize);
        e.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        fs::write(&target, buf).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn archive_avec_ou_sans_dossier_racine() {
        let dir = std::env::temp_dir().join(format!("shiibi-zip-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (nom, racine) in [("Mon Perso (1).zip", "mon-perso/"), ("plat.zip", "")] {
            let f = fs::File::create(dir.join(nom)).unwrap();
            let mut w = zip::ZipWriter::new(f);
            let o = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
            w.start_file(format!("{racine}template.toml"), o).unwrap();
            w.write_all(b"schema = 1\n[meta]\nname = \"Mon perso\"\n").unwrap();
            w.start_file(format!("{racine}textures/body.png"), o).unwrap();
            w.write_all(b"png").unwrap();
            w.start_file("../evasion.txt", o).unwrap();
            w.write_all(b"non").unwrap();
            w.finish().unwrap();
        }
        let faits = unpack_zips(&dir);
        assert_eq!(faits.len(), 2);
        assert!(dir.join("Mon-Perso--1/template.toml").is_file() || dir.join("Mon-Perso-1/template.toml").is_file());
        assert!(dir.join("plat/textures/body.png").is_file());
        assert!(!dir.parent().unwrap().join("evasion.txt").exists(), "chemin hors du dossier refusé");
        assert!(dir.join("plat.zip").is_file(), "l'archive est gardée");
        assert!(unpack_zips(&dir).is_empty(), "pas de redécompression si rien n'a changé");
    }
}
