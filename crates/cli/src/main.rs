use clap::Parser;
use std::path::PathBuf;
#[derive(Parser)]
#[command(about = "PaperBak archive and optical calibration")]
enum Command {
    /// Export an A4 PDF. Simple mode is always unencrypted.
    Encode {
        file: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long, value_enum, default_value = "protected")]
        mode: Mode,
        /// Protected: 4, 5 (default), 6 dots. Simple: 0.5mm, 0.7mm, 1.0mm (default).
        #[arg(long)]
        module: Option<String>,
        #[arg(long, value_enum, default_value = "medium")]
        ecc: Ecc,
        /// Explicitly accept that anybody with the PDF or scans can read this file
        #[arg(long, conflicts_with_all=["words","own_password"])]
        no_encrypt: bool,
        /// Choose a password instead of generating one
        #[arg(long, conflicts_with = "words")]
        own_password: bool,
        /// EFF words in the generated passphrase (default 5)
        #[arg(long,value_parser=clap::value_parser!(u8).range(5..=32))]
        words: Option<u8>,
        /// Extra recovery sheets (default 1 for multi-page data, 0 otherwise)
        #[arg(long,value_parser=clap::value_parser!(u8).range(0..=254))]
        parity_pages: Option<u8>,
    },
    /// Restore one file from unordered PNG or TIFF scans
    Decode {
        /// Use this visible file name instead of the archived name (no path)
        #[arg(long)]
        name: Option<String>,
        /// Assign a printed page number to a simple scan missing both headers
        #[arg(long,value_name="N=SCAN",value_parser=parse_hint)]
        page: Vec<(usize, PathBuf)>,
        #[arg(required = true)]
        scans: Vec<PathBuf>,
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Compare decoded bytes with the original without writing a file
    Verify {
        #[arg(required = true)]
        scans: Vec<PathBuf>,
        #[arg(long)]
        original: PathBuf,
    },
    /// Read the machine header
    Info { scan: PathBuf },
    /// Generate four A4 targets and reference PNG files
    Generate {
        #[arg(short, long, default_value = "calibration")]
        output: PathBuf,
    },
    /// Measure a full-page PNG/TIFF scan
    Analyze {
        scan: PathBuf,
        #[arg(short, long, default_value = "report")]
        output: PathBuf,
    },
}
#[derive(Clone, Copy, clap::ValueEnum)]
enum Mode {
    Protected,
    Simple,
}
fn parse_hint(s: &str) -> std::result::Result<(usize, PathBuf), String> {
    let (n, p) = s.split_once('=').ok_or("expected N=SCAN")?;
    let n = n.parse::<usize>().map_err(|_| "invalid page number")?;
    if n == 0 || p.is_empty() {
        return Err("expected page number starting at 1 and a file path".into());
    }
    Ok((n, p.into()))
}
#[derive(Clone, Copy, clap::ValueEnum)]
enum Ecc {
    Low = 16,
    Medium = 32,
    High = 64,
}
fn main() -> paperbak_core::Result<()> {
    match Command::parse() {
        Command::Encode {
            file,
            output,
            mode,
            module,
            ecc,
            no_encrypt,
            own_password,
            words,
            parity_pages,
        } => {
            if matches!(mode, Mode::Simple) {
                if own_password || words.is_some() || !matches!(ecc, Ecc::Medium) {
                    return Err("simple uses medium ECC and cannot be encrypted".into());
                }
                return paperbak_core::encode_simple(
                    &file,
                    &output,
                    module.as_deref().unwrap_or("1.0mm"),
                    parity_pages,
                );
            }
            let module = match module.as_deref().unwrap_or("5") {
                "4" => 4,
                "5" => 5,
                "6" => 6,
                _ => return Err("protected expects 4, 5 or 6 dots".into()),
            };
            let password = if no_encrypt {
                None
            } else {
                Some(new_password(own_password, words.unwrap_or(5))?)
            };
            paperbak_core::encode(&file, &output, module, ecc as usize, parity_pages, password)
        }
        Command::Decode {
            mut scans,
            name,
            output,
            page,
        } => {
            for (_, path) in &page {
                if !scans.contains(path) {
                    scans.push(path.clone())
                }
            }
            paperbak_core::restore_named(&scans, &output, &page, name.as_deref(), read_password)
                .map(|_| println!("File restored"))
        }
        Command::Verify { scans, original } => {
            paperbak_core::verify(&scans, &original, read_password)
        }
        Command::Info { scan } => paperbak_core::info(&scan),
        Command::Generate { output } => paperbak_core::generate(&output),
        Command::Analyze { scan, output } => paperbak_core::analyze(&scan, &output),
    }
}

use paperbak_core::{Password, Result};

fn read_password() -> Result<Password> {
    let password = Password::new(rpassword::prompt_password("Password: ")?);
    if password.is_empty() {
        return Err("empty password".into());
    }
    Ok(password)
}

use paperbak_core::phrase;
fn new_password(own: bool, n: u8) -> Result<Password> {
    use std::io::Write;
    // On compatible terminals keep the generated phrase off the normal
    // scrollback, restoring the screen on success, mismatch, or I/O error.
    struct Screen(std::fs::File);
    impl Drop for Screen {
        fn drop(&mut self) {
            let _ = self.0.write_all(b"\x1b[2J\x1b[?1049l");
        }
    }
    let mut screen = None;
    let pass = if own {
        let p = read_password()?;
        if p.chars().count() < 12 || p.chars().all(|v| p.starts_with(v)) {
            eprintln!("Warning: weak password. Consider a longer, unique passphrase.");
        }
        p
    } else {
        let p = phrase(n)?;
        let mut tty = std::fs::OpenOptions::new().write(true).open("/dev/tty")?;
        if std::env::var("TERM").is_ok_and(|term| term != "dumb" && !term.is_empty()) {
            screen = Some(Screen(tty.try_clone()?));
            tty.write_all(b"\x1b[?1049h\x1b[2J\x1b[H")?;
        }
        writeln!(
            tty,
            "Store this passphrase separately. It cannot be recovered.\n{}",
            p.as_str()
        )?;
        p
    };
    let check = Password::new(rpassword::prompt_password("Repeat password: ")?);
    drop(screen);
    if check != pass {
        return Err("passwords do not match".into());
    }
    Ok(pass)
}
