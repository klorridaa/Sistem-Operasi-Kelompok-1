#![windows_subsystem = "windows"]

use rand::Rng;
use std::env;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

const MIN_BYTES: usize = 10 * 1024 * 1024; // Minimal 5 MB (5.242.880 byte)
const MAX_EXTRA_BYTES: usize = 3 * 1024 * 1024; // Tambahan acak hingga +3 MB
const INTERVAL_SECONDS: u64 = 3;

fn get_candidate_base_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Ok(public) = env::var("PUBLIC") {
        dirs.push(PathBuf::from(public).join("LabSimArtifacts"));
    }
    if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
        dirs.push(PathBuf::from(local_app_data).join("Temp").join("SysSimCache"));
    }
    if let Ok(temp) = env::var("TEMP") {
        dirs.push(PathBuf::from(temp).join("WinDiagSim"));
    }

    if dirs.is_empty() {
        dirs.push(PathBuf::from(r"C:\LabSim\Artifacts"));
    }

    dirs
}

fn generate_random_subdir(base: &PathBuf, rng: &mut impl Rng) -> PathBuf {
    let sub_names = [
        "wudf_cache",
        "netprof_svc",
        "fontdrv_tmp",
        "cryptnet_bak",
        "spool_staging",
        "wer_dump_sim",
    ];
    let chosen_sub = sub_names[rng.gen_range(0..sub_names.len())];
    let suffix: u32 = rng.gen_range(1000..9999);
    base.join(format!("{}_{}", chosen_sub, suffix))
}

fn generate_system_like_filename(rng: &mut impl Rng) -> String {
    let prefixes = [
        "svchost",
        "lsass",
        "winlogon",
        "csrss",
        "services",
        "spoolsv",
        "conhost",
        "dllhost",
        "taskhostw",
        "ctfmon",
    ];
    let suffixes = ["_cache", "_log", "_tmp", "_svc", "_chk", "_bak"];
    let extensions = ["dat", "dll", "sys", "log", "tmp", "bin"];

    let p = prefixes[rng.gen_range(0..prefixes.len())];
    let s = suffixes[rng.gen_range(0..suffixes.len())];
    let ext = extensions[rng.gen_range(0..extensions.len())];
    let num: u16 = rng.gen_range(100..999);

    format!("{}{}_{}.{}", p, s, num, ext)
}

fn create_file_at_least_5mb(target_file: &PathBuf, rng: &mut impl Rng) -> std::io::Result<usize> {
    if let Some(parent) = target_file.parent() {
        fs::create_dir_all(parent)?;
    }

    let total_size = MIN_BYTES + rng.gen_range(0..=MAX_EXTRA_BYTES);
    let file = File::create(target_file)?;
    let mut writer = BufWriter::with_capacity(64 * 1024, file);

    // Blok pseudo-random 64 KB agar ukuran file real >= 5 MB dan tidak mudah terkompresi nol
    let mut chunk = vec![0u8; 64 * 1024];
    rng.fill(&mut chunk[..]);

    let mut written = 0usize;
    while written < total_size {
        let remaining = total_size - written;
        let to_write = remaining.min(chunk.len());
        writer.write_all(&chunk[..to_write])?;
        written += to_write;
    }

    writer.flush()?;
    Ok(written)
}

fn main() {
    let mut rng = rand::thread_rng();
    let bases = get_candidate_base_dirs();

    loop {
        let base = &bases[rng.gen_range(0..bases.len())];
        let target_dir = generate_random_subdir(base, &mut rng);
        let file_name = generate_system_like_filename(&mut rng);
        let full_path = target_dir.join(file_name);

        let _ = create_file_at_least_5mb(&full_path, &mut rng);

        thread::sleep(Duration::from_secs(INTERVAL_SECONDS));
    }
}