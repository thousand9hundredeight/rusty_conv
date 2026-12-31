use image::{ImageFormat, ImageReader};
use std::path::Path;

pub fn convert(input: &Path, output: &Path, quality: Option<u8>) -> anyhow::Result<()> {
    let img = ImageReader::open(input)?.decode()?;

    let format = ImageFormat::from_path(output)?;

    match format {
        ImageFormat::Ico => {
            save_ico(&img, output)?;
        }
        ImageFormat::Jpeg => {
            let rgb = img.to_rgb8();
            let mut file = std::fs::File::create(output)?;
            let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
                &mut file,
                quality.unwrap_or(90),
            );
            encoder.encode_image(&rgb)?;
        }
        ImageFormat::WebP => {
            let mut file = std::fs::File::create(output)?;
            let encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut file);
            encoder.encode(
                &img.to_rgba8(),
                img.width(),
                img.height(),
                image::ExtendedColorType::Rgba8,
            )?;
        }
        _ => {
            img.save_with_format(output, format)?;
        }
    }

    println!("Done: {} → {}", input.display(), output.display());
    Ok(())
}

fn save_ico(img: &image::DynamicImage, path: &Path) -> anyhow::Result<()> {
    let sizes = [16u32, 32, 48];
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);

    for size in sizes {
        let rgba = image::imageops::resize(img, size, size, image::imageops::FilterType::Lanczos3);

        let raw_data = rgba.into_raw();

        let icon_image = ico::IconImage::from_rgba_data(size, size, raw_data);
        icon_dir.add_entry(ico::IconDirEntry::encode(&icon_image)?);
    }

    let file = std::fs::File::create(path)?;
    icon_dir.write(file)?;
    Ok(())
}

pub fn rsz_image(
    input: &Path,
    output: &Path,
    width: u32,
    height: Option<u32>,
    exact: bool,
    filter: &str,
) -> anyhow::Result<()> {
    let img = image::ImageReader::open(input)?.decode()?;
    
    let filter_type = match filter.to_lowercase().as_str() {
        "nearest" => image::imageops::FilterType::Nearest,
        "triangle" => image::imageops::FilterType::Triangle,
        "catrom" => image::imageops::FilterType::CatmullRom,
        "gaussian" => image::imageops::FilterType::Gaussian,
        "lanczos" => image::imageops::FilterType::Lanczos3,
        _ => anyhow::bail!("Unknown filter: {}. Use: nearest, triangle, catrom, gaussian, lanczos", filter),
    };

    let resized = if exact {
        let h = height.unwrap_or(width);
        image::imageops::resize(&img, width, h, filter_type)
    } else {
        match height {
            Some(h) => {
                let ratio = (width as f32 / img.width() as f32)
                    .min(h as f32 / img.height() as f32);
                let new_w = (img.width() as f32 * ratio).round() as u32;
                let new_h = (img.height() as f32 * ratio).round() as u32;
                image::imageops::resize(&img, new_w, new_h, filter_type)
            }
            None => {
                let ratio = width as f32 / img.width() as f32;
                let new_h = (img.height() as f32 * ratio).round() as u32;
                image::imageops::resize(&img, width, new_h, filter_type)
            }
        }
    };

    resized.save(output)?;
    
    println!("Done! Size changed: {} -> {}x{}", 
             output.display(), 
             resized.width(), 
             resized.height());
    Ok(())
}