use anyhow::anyhow;
use clap::Parser;
use ddc::Ddc;
use std::{fs::read_to_string, path::PathBuf, process::Command};

#[derive(Parser, Debug)]
struct Cli {
    #[arg(short, long)]
    init: bool,
    #[arg(short, long)]
    bus: Option<u8>,
    feature_code: Option<u8>,
    feature_value: Option<u16>,
}

fn init() -> anyhow::Result<()> {
    Command::new("sh")
        .arg("-c")
        .arg(r#"ddcutil detect | grep I2C | cut -d ":" -f2 | tr -d '[:space:]' > /tmp/ddcmod"#)
        .spawn()?
        .wait()?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    if cli.init {
        return init();
    }

    let bus = match cli.bus {
        Some(bus_number) => format!("/dev/i2c-{}", bus_number),
        None => {
            let cache = read_to_string("/tmp/ddcmod");
            match cache {
                Ok(cached) => cached,
                Err(_) => {
                    return Err(anyhow!(
                        "Bus number is unknown. `ddcmod --init` or `ddcmod --bus <number>` may help."
                    ));
                }
            }
        }
    };

    let path = PathBuf::from(bus);
    if !path.exists() || path.is_dir() {
        println!("Invalid bus: {}", path.to_string_lossy().into_owned());
    }

    let feature_code = match cli.feature_code {
        Some(feature_code) => feature_code,
        None => return Err(anyhow!("Feature code is not set")),
    };

    let mut ddc = ddc_i2c::from_i2c_device(path)?;
    if let Some(v) = cli.feature_value {
        ddc.set_vcp_feature(feature_code, v)?;
    } else {
        let value = ddc.get_vcp_feature(feature_code)?;
        println!("{} {}", value.value(), value.maximum());
    }
    Ok(())
}
