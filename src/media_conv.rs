use std::path::Path;
use std::process::Command;

pub fn convert_video(input: &Path, output_path: &Path, codec: Option<&str>) -> anyhow::Result<()> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-i").arg(input).arg("-y").arg("-v").arg("warning");

    match codec {
        Some(c) => {
            cmd.arg("-c:v").arg(c);
        }
        None => {
            let ext = output_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            match ext {
                "mp4" => {
                    cmd.arg("-c:v").arg("libx264").arg("-preset").arg("fast");
                }
                "webm" => {
                    cmd.arg("-c:v").arg("libvpx-vp9");
                }
                _ => {}
            }
        }
    }
    cmd.arg(output_path);
    let result = cmd.output()?;
    if !result.status.success() {
        anyhow::bail!("FFmpeg err: {}", String::from_utf8_lossy(&result.stderr));
    }
    println!("Ok, it's done: {}", output_path.display());
    Ok(())
}

pub fn extract_audio(input: &Path, output_path: &Path, bitrate: &str) -> anyhow::Result<()> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-i")
        .arg(input)
        .arg("-vn")
        .arg("-y")
        .arg("-b:a")
        .arg(bitrate);

    let ext = output_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "mp3" => {
            cmd.arg("-c:a").arg("libmp3lame");
        }
        "aac" | "m4a" => {
            cmd.arg("-c:a").arg("aac");
        }
        "ogg" => {
            cmd.arg("-c:a").arg("libvorbis");
        }
        "flac" => {
            cmd.arg("-c:a").arg("flac");
        }
        "wav" => {
            cmd.arg("-c:a").arg("pcm_s16le");
        }
        _ => anyhow::bail!("Unsupported audio format: {}", ext),
    }

    cmd.arg(output_path);

    let result = cmd.output()?;
    if !result.status.success() {
        anyhow::bail!("Err: {}", String::from_utf8_lossy(&result.stderr));
    }

    println!("Ok, it's done: {}", output_path.display());
    Ok(())
}
