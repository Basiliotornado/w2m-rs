use crate::reader::Reader;
use std::io::BufReader;

pub struct Wav {
    pub samplerate: u32,
    pub channels: u16,
    pub data: Vec<f32>,
}

impl Wav {
    pub fn load(path: &std::path::Path) -> Result<Self, &str> {
        let file = std::fs::File::open(path).unwrap();
        let mut reader = Reader::new(BufReader::new(file));

        // I added error handling and now live in unwrap hell
        if !reader.check_header("RIFF").unwrap() {
            return Err("Not a WAV file!");
        }

        let file_size = reader.read_type::<u32, 4>().unwrap();

        if !reader.check_header("WAVE").unwrap() {
            return Err("No WAVE header!");
        }
        if !reader.riff_skip_to_header("fmt ").unwrap() {
            return Err("Could not find fmt.");
        }

        let bloc_size = reader.read_type::<u32, 4>().unwrap();
        let audio_format = reader.read_type::<u16, 2>().unwrap(); // 1: int, 3: float
        let channels = reader.read_type::<u16, 2>().unwrap();
        let samplerate = reader.read_type::<u32, 4>().unwrap();
        let byte_per_sec = reader.read_type::<u32, 4>().unwrap();
        let byte_per_block = reader.read_type::<u16, 2>().unwrap();
        let bits_per_sample = reader.read_type::<u16, 2>().unwrap();

        println!("Size: {file_size}, BlocSize: {bloc_size}, AudioFormat: {audio_format}, Channels: {channels}, Samplerate: {samplerate}\nBytePerSec: {byte_per_sec} BytePerBlock: {byte_per_block}, BitsPerSample: {bits_per_sample}");

        if bloc_size as i32 - 16 > 0 {
            reader.read((bloc_size - 16) as usize);
        }

        if !reader.riff_skip_to_header("data").unwrap() {
            return Err("Could not find data.");
        }

        let block_size = reader.read_type::<u32, 4>().unwrap();
        let samples = block_size / (bits_per_sample as u32 / 8);

        if block_size == u32::MAX {
            return Err("Invalid block size");
        }
        let mut data = vec![0f32; samples as usize];

        println!("BlockSize: {block_size}, Samples: {samples}");

        if audio_format == 1 {
            for i in 0..samples as usize {
                data[i] = reader.read_type::<i16, 2>().unwrap() as f32 / i16::MAX as f32;
            }
        } else if audio_format == 3 {
            for i in 0..samples as usize {
                data[i] = reader.read_type::<f32, 4>().unwrap() as f32;
            }
        }
        // return Err("Hey");

        Ok(Self {
            samplerate,
            channels,
            data,
        })
    }
}