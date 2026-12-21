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
