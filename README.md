# rusty-conv

**rusty-conv** is a Rust-based CLI utility for converting and processing media files (images, video, and audio) with a focus on simplicity and speed.

## Features

- **Image Conversion** - PNG, JPEG, WebP, ICO, BMP, TIFF, GIF (input);
- **Video Conversion** - MP4, WebM, MKV, MOV, AVI (via FFmpeg);
- **Audio Extraction** - MP3, AAC, FLAC, OGG, WAV from video files;
- **Media Trimming** - Cut video/audio by timeline;
- **GIF Creation** - Convert video clips to animated GIF with quality presets;
- **Resizing** - Batch resize images and video with aspect ratio control.

**Dependencies:** FFmpeg (required for video/audio/GIF operations)

## Installation

```bash
cargo build --release
sudo cp target/release/rusty-conv /usr/local/bin/conv 
```

## Quick Start

```
# convert image
conv img photo.png photo.jpg

# extract audio from video
conv xtr video.mp4 audio.mp3

# create GIF from video segment
conv gif clip.gif --timeline 0:14-0:32 --quality high

# resize image to 320px width
conv rsz photo.png thumb.png -w 320

# resize video to 720p
conv vrsz video.mp4 hd.mp4 -w 1280
```

### Commands

| Command | Description                                                |
| ------- | ---------------------------------------------------------- |
| `img`   | Convert images between formats (PNG, JPG, WebP, ICO, etc.) |
| `av`    | Convert video/audio containers and codecs                  |
| `xtr`   | Extract audio track from video files                       |
| `cut`   | Trim media by timeline (`START-END`)                       |
| `gif`   | Create animated GIF from video with quality presets        |
| `rsz`   | Resize images (with optional exact dimensions)             |
| `vrsz`  | Resize video (with optional aspect ratio preservation)     |
## Flags & Options

### `img` — Image Conversion

- `-q, --quality <0-100>` — Output quality (default: 90)
    

### `xtr` — Audio Extraction

- `-b, --bitrate <VALUE>` — Audio bitrate (default: 192k)
    

### `cut` — Media Trimming

- `-t, --timeline <START-END>` — Time range (e.g., `0:17-0:31`)
    

### `gif` — GIF Creation

- `-t, --timeline <START-END>` — Video segment to convert
    
- `-q, --quality <low/med/high>` — Quality preset (default: `low`)
    
- `-w, --width <PX>` — Output width
    
- `-f, --fps <NUM>` — Frames per second
    

### `rsz` / `vrsz` — Resizing

- `-w, --width <PX>` — Target width (required)
    
- `-h, --height <PX>` — Target height (optional)
    
- `-e, --exact` — Ignore aspect ratio (`rsz` only)
    
- `-k, --keep-aspect` — Preserve aspect ratio (`vrsz` only)

## Examples

```
# png -> ico (favicon)
conv img logo.png favicon.ico

# extract lossless audio
conv xtr concert.mp4 music.flac

# cut video with timeline
conv cut input.mp4 output.mp4 --timeline 00:01:00-00:02:30

# create hq gif
conv gif meme.gif --timeline 0:05-0:10 --quality high

# resize image to exact square (distorts if not square)
conv rsz avatar.jpg square.jpg -w 256 -h 256 --exact

# resize video preserving aspect ratio
conv vrsz movie.mp4 movie_480p.mp4 -w 854 -h 480 --keep-aspect
```
