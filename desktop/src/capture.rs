//! Saves a page as one long picture or PDF. The platforms deliver the page in slices, which are
//! written as they come, so a long page never has to be in memory as a whole.

use crate::Proxy;
use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, Sender, channel},
    thread,
};

/// In CSS pixels. Endless pages have to stop somewhere.
#[cfg(not(target_os = "linux"))]
pub const TALLEST: f64 = 60_000.0;
/// Divides evenly at the usual display scales.
#[cfg(windows)]
pub const SLICE: f64 = 4000.0;

/// Moves through the page so that pictures that load late are there. Returns how long that takes.
pub const SCROLL_SCRIPT: &str = r"(()=>{const h=innerHeight,n=Math.min(Math.ceil(document.documentElement.scrollHeight/h),60),x=scrollX,y=scrollY;
const go=(x,y)=>scrollTo({left:x,top:y,behavior:'instant'});
for(let i=1;i<=n;i++)setTimeout(()=>go(x,i*h),i*60);setTimeout(()=>go(x,y),(n+1)*60);return (n+1)*60+400})()";

pub enum Piece {
    /// A PNG file with the next part of the page.
    #[cfg(any(test, target_os = "macos"))]
    Png(Vec<u8>),
    #[cfg(windows)]
    PngBase64(String),
    /// Red, green and blue bytes.
    #[cfg(target_os = "linux")]
    Rgb(Slice),
    /// The whole page as a PDF.
    #[cfg(target_os = "macos")]
    Pdf(Vec<u8>),
    Failed(String),
}

pub struct Slice {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// The size of the whole picture in CSS pixels, then its parts from top to bottom.
pub enum Part {
    Size(f64, f64),
    Piece(Piece),
    End,
}

#[derive(Clone)]
pub struct Sink(Sender<Part>);

impl Sink {
    pub fn size(&self, width: f64, height: f64) {
        let _ = self.0.send(Part::Size(width, height));
    }

    pub fn piece(&self, piece: Piece) {
        let _ = self.0.send(Part::Piece(piece));
    }

    /// Works before the size is known, too.
    pub fn fail(&self, error: String) {
        self.size(1.0, 1.0);
        self.piece(Piece::Failed(error));
    }

    pub fn end(&self) {
        let _ = self.0.send(Part::End);
    }
}

/// Writes what arrives in the returned sink, on its own thread. `done` gets an error text or nothing.
pub fn start(path: PathBuf, proxy: Proxy, done: impl FnOnce(Option<String>) -> crate::Msg + Send + 'static) -> Sink {
    let (sender, parts) = channel();
    thread::spawn(move || {
        let error = write(&path, &parts).err().map(|e| e.to_string());
        if error.is_some() {
            let _ = std::fs::remove_file(&path);
        }
        let _ = proxy.send_event(done(error));
    });
    Sink(sender)
}

fn bad(text: impl Into<String>) -> io::Error {
    io::Error::other(text.into())
}

fn write(path: &Path, parts: &Receiver<Part>) -> io::Result<()> {
    let as_pdf = path.extension().is_some_and(|e| e == "pdf");
    let Ok(Part::Size(width, height)) = parts.recv() else { return Err(bad("nothing arrived")) };
    let mut out: Option<Output> = None;
    let mut add = |slice: Slice| -> io::Result<()> {
        let scale = f64::from(slice.width) / width;
        if out.is_none() {
            let file = BufWriter::new(File::create(path)?);
            let total = ((height * scale).round() as u32).max(1);
            out = Some(if as_pdf { Output::Pdf(Pdf::new(file, width, height, scale)?) } else { Output::Png(Tall::new(file, slice.width, total)?) });
        }
        match out.as_mut() {
            Some(Output::Pdf(pdf)) => pdf.add(&slice),
            Some(Output::Png(png)) => png.add(&slice),
            None => Ok(()),
        }
    };
    loop {
        match parts.recv().map_err(|_| bad("the page went away"))? {
            Part::Piece(Piece::Failed(text)) => return Err(bad(text)),
            #[cfg(any(test, target_os = "macos"))]
            Part::Piece(Piece::Png(png)) => add(decode(&png)?)?,
            #[cfg(windows)]
            Part::Piece(Piece::PngBase64(text)) => {
                use base64::Engine;
                add(decode(&base64::prelude::BASE64_STANDARD.decode(text).map_err(|_| bad("not base64"))?)?)?;
            }
            #[cfg(target_os = "linux")]
            Part::Piece(Piece::Rgb(slice)) => add(slice)?,
            #[cfg(target_os = "macos")]
            Part::Piece(Piece::Pdf(pdf)) if as_pdf => return std::fs::write(path, pdf),
            #[cfg(target_os = "macos")]
            Part::Piece(Piece::Pdf(pdf)) => crate::platform::draw_pdf(&pdf, &mut add)?,
            Part::Size(..) => {}
            Part::End => break,
        }
    }
    match out {
        Some(Output::Pdf(pdf)) => pdf.finish(),
        Some(Output::Png(png)) => png.finish(),
        None => Err(bad("the page is empty")),
    }
}

enum Output {
    Pdf(Pdf),
    Png(Tall),
}

#[cfg_attr(target_os = "linux", allow(dead_code))]
fn decode(png: &[u8]) -> io::Result<Slice> {
    let mut decoder = png::Decoder::new(io::Cursor::new(png));
    decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut bytes = vec![0; reader.output_buffer_size().ok_or_else(|| bad("too large"))?];
    let info = reader.next_frame(&mut bytes)?;
    bytes.truncate(info.buffer_size());
    let rgb = match info.color_type.samples() {
        3 => bytes,
        4 => bytes.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect(),
        1 => bytes.iter().flat_map(|g| [*g; 3]).collect(),
        _ => return Err(bad("unexpected colours")),
    };
    Ok(Slice { width: info.width, height: info.height, rgb })
}

fn encoder<W: Write>(out: W, width: u32, height: u32) -> png::Encoder<'static, W> {
    let mut encoder = png::Encoder::new(out, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder
}

/// One PNG that is written slice by slice.
struct Tall {
    out: png::StreamWriter<'static, BufWriter<File>>,
    row: usize,
    rows_left: u32,
}

impl Tall {
    fn new(file: BufWriter<File>, width: u32, height: u32) -> io::Result<Self> {
        let out = encoder(file, width, height).write_header()?.into_stream_writer()?;
        Ok(Self { out, row: width as usize * 3, rows_left: height })
    }

    fn add(&mut self, slice: &Slice) -> io::Result<()> {
        if slice.width as usize * 3 != self.row {
            return Err(bad("the window changed size"));
        }
        // Rounding can make the parts a pixel longer than the whole.
        let rows = slice.height.min(self.rows_left);
        self.rows_left -= rows;
        self.out.write_all(&slice.rgb[..rows as usize * self.row])
    }

    fn finish(mut self) -> io::Result<()> {
        let white = vec![255; self.row];
        for _ in 0..self.rows_left {
            self.out.write_all(&white)?;
        }
        Ok(self.out.finish()?)
    }
}

/// One PDF page with the slices below each other. PDF can hold PNG data as it is.
struct Pdf {
    out: BufWriter<File>,
    at: usize,
    objects: Vec<usize>,
    /// Points per pixel of the slices.
    unit: f64,
    size: (f64, f64),
    y: f64,
    content: String,
}

impl Pdf {
    fn new(out: BufWriter<File>, width: f64, height: f64, scale: f64) -> io::Result<Self> {
        // Readers take pages of up to 200 inches, so longer ones become narrower.
        let points = (14_400.0 / height).min(0.75);
        let size = (width * points, height * points);
        let mut pdf = Self { out, at: 0, objects: vec![0; 3], unit: points / scale, size, y: size.1, content: String::new() };
        pdf.put(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n")?;
        Ok(pdf)
    }

    fn put(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.at += bytes.len();
        self.out.write_all(bytes)
    }

    fn add(&mut self, slice: &Slice) -> io::Result<()> {
        let mut file = Vec::new();
        encoder(&mut file, slice.width, slice.height).write_header()?.write_image_data(&slice.rgb)?;
        let data = image_data(&file);
        let id = self.objects.len();
        self.objects.push(self.at);
        let (w, h) = (slice.width, slice.height);
        self.put(
            format!(
                "{} 0 obj\n<</Type/XObject/Subtype/Image/Width {w}/Height {h}/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/FlateDecode/DecodeParms<</Predictor 15/Colors 3/BitsPerComponent 8/Columns {w}>>/Length {}>>\nstream\n",
                id + 1,
                data.len()
            )
            .as_bytes(),
        )?;
        self.put(&data)?;
        self.put(b"\nendstream\nendobj\n")?;
        let (width, height) = (f64::from(w) * self.unit, f64::from(h) * self.unit);
        self.y -= height;
        self.content += &format!("q {width:.3} 0 0 {height:.3} 0 {:.3} cm /I{id} Do Q\n", self.y);
        Ok(())
    }

    fn finish(mut self) -> io::Result<()> {
        let images: String = (3..self.objects.len()).map(|i| format!("/I{i} {} 0 R", i + 1)).collect();
        let (w, h) = self.size;
        let last = self.objects.len() + 1;
        for (index, body) in [
            (0, "<</Type/Catalog/Pages 2 0 R>>".to_owned()),
            (1, "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_owned()),
            (2, format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 {w:.3} {h:.3}]/Resources<</XObject<<{images}>>>>/Contents {last} 0 R>>")),
            (last - 1, format!("<</Length {}>>\nstream\n{}endstream", self.content.len(), self.content)),
        ] {
            let at = self.at;
            if index < self.objects.len() { self.objects[index] = at } else { self.objects.push(at) }
            self.put(format!("{} 0 obj\n{body}\nendobj\n", index + 1).as_bytes())?;
        }
        let start = self.at;
        let count = self.objects.len() + 1;
        let table: String = self.objects.iter().map(|at| format!("{at:010} 00000 n \n")).collect();
        self.put(format!("xref\n0 {count}\n0000000000 65535 f \n{table}trailer\n<</Size {count}/Root 1 0 R>>\nstartxref\n{start}\n%%EOF\n").as_bytes())?;
        self.out.flush()
    }
}

/// Joins the compressed parts of a PNG file.
fn image_data(png: &[u8]) -> Vec<u8> {
    let (mut data, mut rest) = (Vec::new(), &png[8..]);
    while let Some((head, after)) = rest.split_first_chunk::<8>() {
        let length = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        if &head[4..] == b"IDAT" {
            data.extend_from_slice(&after[..length]);
        }
        rest = &after[length + 4..];
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("ingun-capture-{}-{name}", std::process::id()));
        let (send, parts) = channel();
        let sink = Sink(send);
        sink.size(10.0, 25.0);
        for colour in [10, 20, 30] {
            let mut png = Vec::new();
            encoder(&mut png, 20, 20).write_header().unwrap().write_image_data(&[colour; 20 * 20 * 3]).unwrap();
            sink.piece(Piece::Png(png));
        }
        sink.end();
        write(&path, &parts).unwrap();
        path
    }

    #[test]
    fn slices_become_one_picture() {
        let picture = decode(&std::fs::read(page("a.png")).unwrap()).unwrap();
        // The third slice is cut at the end of the page.
        assert_eq!((picture.width, picture.height), (20, 50));
        assert_eq!([0, 19, 20, 49].map(|row| picture.rgb[row * 60]), [10, 10, 20, 30]);
    }

    #[test]
    fn slices_become_one_pdf_page() {
        let bytes = std::fs::read(page("a.pdf")).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("/MediaBox[0 0 7.500 18.750]") && text.contains("/Count 1"));
        let start: usize = text.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
        assert!(bytes[start..].starts_with(b"xref"));
        let table = std::str::from_utf8(&bytes[start..]).unwrap();
        for (i, line) in table.lines().skip(3).take_while(|l| l.ends_with("n ")).enumerate() {
            let at: usize = line[..10].parse().unwrap();
            assert!(bytes[at..].starts_with(format!("{} 0 obj", i + 1).as_bytes()), "object {}", i + 1);
        }
    }
}
