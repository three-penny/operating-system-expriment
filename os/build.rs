use std::env;
use std::fs::{self, File};
use std::io::{Result, Write};
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let app_dir = manifest_dir.join("../user/src/bin");
    let target_dir = manifest_dir.join("../user/target/riscv64gc-unknown-none-elf/release");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed={}", app_dir.display());

    if let Err(error) = insert_app_data(&app_dir, &target_dir, &out_dir) {
        panic!("failed to embed user applications: {error}");
    }
}

fn insert_app_data(app_dir: &Path, target_dir: &Path, out_dir: &Path) -> Result<()> {
    let mut apps: Vec<String> = fs::read_dir(app_dir)?
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()?.to_str()? == "rs")
                .then(|| path.file_stem()?.to_str().map(str::to_owned))
                .flatten()
        })
        .collect();
    apps.sort();
    if apps.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no user applications found",
        ));
    }
    assert!(apps.len() <= 16, "supports at most 16 applications");

    let mut output = File::create(out_dir.join("link_app.S"))?;
    writeln!(
        output,
        ".align 3\n.section .data\n.global _num_app\n_num_app:\n    .quad {}",
        apps.len()
    )?;
    for index in 0..apps.len() {
        let binary = target_dir.join(&apps[index]);
        println!("cargo:rerun-if-changed={}", binary.display());
        if !binary.is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!(
                    "{} is missing; build user applications first",
                    binary.display()
                ),
            ));
        }
        let size = fs::metadata(&binary)?.len();
        assert!(
            (1..=0x100000).contains(&size),
            "invalid application image size: {size}"
        );
        writeln!(output, "    .quad app_{index}_start")?;
    }
    writeln!(output, "    .quad app_{}_end", apps.len() - 1)?;

    writeln!(output, ".global _app_names\n_app_names:")?;
    for name in &apps {
        assert!(name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
        writeln!(output, "    .asciz \"{name}\"")?;
    }
    writeln!(output, ".balign 8")?;
    for (index, app) in apps.iter().enumerate() {
        let binary = target_dir.join(app);
        let escaped = binary
            .to_string_lossy()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        writeln!(
            output,
            "\n.section .data\n.global app_{index}_start\n.global app_{index}_end\napp_{index}_start:\n    .incbin \"{escaped}\"\napp_{index}_end:"
        )?;
    }
    Ok(())
}
