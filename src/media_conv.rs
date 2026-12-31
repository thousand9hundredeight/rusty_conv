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

pub fn cut_media(input: &Path, output_path: &Path, timeline: &str) -> anyhow::Result<()> {
    let parts: Vec<&str> = timeline.split('-').collect();
    if parts.len() != 2 {
        anyhow::bail!("Incorrect timeline. Please use: 0:17-0:31 or 00:00:17-00:00:31");
    }

    let start = parts[0].trim();
    let end = parts[1].trim();

    if start.is_empty() || end.is_empty() {
        anyhow::bail!("Start and end times cannot be empty");
    }

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-i")
        .arg(input)
        .arg("-y")
        .arg("-ss")
        .arg(start)
        .arg("-to")
        .arg(end)
        .arg("-c")
        .arg("copy")
        .arg("-avoid_negative_ts")
        .arg("make_zero");

    let ext = output_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "mp3" => {
            cmd.arg("-c:a").arg("libmp3lame").arg("-q:a").arg("2");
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
        _ => {}
    }

    cmd.arg(output_path);

    let result = cmd.output()?;
    if !result.status.success() {
        anyhow::bail!("Cut err: {}", String::from_utf8_lossy(&result.stderr));
    }

    println!("Done: {} ({} -> {})", output_path.display(), start, end);
    Ok(())
}

pub fn video_to_gif(
    input: &Path,
    output_path: &Path,
    timeline: Option<&str>,
    quality: &str,
    custom_width: Option<u32>,
    custom_fps: Option<u32>,
) -> anyhow::Result<()> {
    // timeline: start-end
    let (start, end) = if let Some(tl) = timeline {
        let parts: Vec<&str> = tl.split('-').collect();
        if parts.len() != 2 {
            anyhow::bail!("Invalid timeline format! Use: 00:00:14-00:00:32 or 0:14-0:32");
        }
        (Some(parts[0].trim()), Some(parts[1].trim()))
    } else {
        (None, None)
    };

    // quality presets
    let (width, fps) = match quality.to_lowercase().as_str() {
        "low" => (320, 8),
        "med" => (480, 12),
        "high" => (640, 24),
        _ => anyhow::bail!("Unknown quality: {}. Use: low, med, high", quality),
    };

    let final_width = custom_width.unwrap_or(width);
    let final_fps = custom_fps.unwrap_or(fps);

    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-i").arg(input).arg("-y");

    // Таймлайн
    if let Some(s) = start {
        cmd.arg("-ss").arg(s);
    }
    if let Some(e) = end {
        cmd.arg("-to").arg(e);
    }

    let filter = format!(
        "fps={},scale={}:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=256[p];[s1][p]paletteuse=dither=bayer",
        final_fps, final_width
    );

    cmd.arg("-vf")
        .arg(filter)
        .arg("-loop")
        .arg("0")
        .arg(output_path);

    let result = cmd.output()?;
    if !result.status.success() {
        anyhow::bail!(
            "Error creating GIF: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    println!(
        "GIF created: {} ({}px, {}fps, quality: {})",
        output_path.display(),
        final_width,
        final_fps,
        quality
    );
    Ok(())
}

pub fn rsz_video(
    input: &Path,
    output_path: &Path,
    width: u32,
    height: Option<u32>,
    keep_aspect: bool,
    codec: &str,
) -> anyhow::Result<()> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-i").arg(input)
       .arg("-y")
       .arg("-c:v").arg(codec);

    let scale_filter = if keep_aspect {
        match height {
            Some(h) => format!("scale={}:{}:force_original_aspect_ratio=decrease", width, h),
            None => format!("scale={}:-2", width),
        }
    } else {
        match height {
            Some(h) => format!("scale={}:{}", width, h),
            None => format!("scale={}:{}", width, width),
        }
    };

    cmd.arg("-vf").arg(scale_filter);

    let ext = output_path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if ext == "mp4" || ext == "mkv" || ext == "mov" {
        cmd.arg("-c:a").arg("aac").arg("-b:a").arg("128k");
    } else if ext == "webm" {
        cmd.arg("-c:a").arg("libopus").arg("-b:a").arg("96k");
    }

    cmd.arg(output_path);

    let result = cmd.output()?;
    if !result.status.success() {
        anyhow::bail!("Video resizing error: {}", String::from_utf8_lossy(&result.stderr));
    }

    println!("Done! Video size changed: {} ({}x{})", 
             output_path.display(), width, 
             height.unwrap_or(width));
    Ok(())
}
