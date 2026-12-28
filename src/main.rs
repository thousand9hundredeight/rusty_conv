mod img_conv;
mod media_conv;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "convert")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Img {
        input: PathBuf,
        output: PathBuf,
        #[arg(short, long)]
        quality: Option<u8>,
    },
    Av {
        input: PathBuf,
        output: PathBuf,
        #[arg(short, long)]
        codec: Option<String>,
    },
    Xtr {
        input: PathBuf,
        output: PathBuf,
        #[arg(short, long, default_value = "192k")]
        bitrate: String,
    },
    Cut {
        input: PathBuf,
        output: PathBuf,
        #[arg(short, long)]
        timeline: String,
    },
    Gif {
        input: PathBuf,
        output: PathBuf,
        #[arg(short, long)]
        timeline: Option<String>,
        // default preset is low
        #[arg(short, long, default_value = "low")]
        quality: String,
        #[arg(short, long)]
        width: Option<u32>,
        #[arg(short, long)]
        fps: Option<u32>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Img {
            input,
            output,
            quality,
        } => {
            img_conv::convert(&input, &output, quality)?;
        }
        Commands::Av {
            input,
            output,
            codec,
        } => {
            media_conv::convert_video(&input, &output, codec.as_deref())?;
        }
        Commands::Xtr {
            input,
            output,
            bitrate,
        } => {
            media_conv::extract_audio(&input, &output, &bitrate)?;
        }
        Commands::Cut {
            input,
            output,
            timeline,
        } => {
            media_conv::cut_media(&input, &output, &timeline)?;
        }
        Commands::Gif {
            input,
            output,
            timeline,
            quality,
            width,
            fps,
        } => {
            media_conv::video_to_gif(&input, &output, timeline.as_deref(), &quality, width, fps)?;
        }
    }

    Ok(())
}
