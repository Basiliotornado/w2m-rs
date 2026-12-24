use std::io::Read;

pub trait FromLeBytes<const N: usize> {
    fn from_bytes(bytes: [u8; N]) -> Self;
}
impl FromLeBytes<4> for u32 {
    fn from_bytes(bytes: [u8; 4]) -> Self {
        u32::from_le_bytes(bytes)
    }
}
impl FromLeBytes<4> for f32 {
    fn from_bytes(bytes: [u8; 4]) -> Self {
        f32::from_le_bytes(bytes)
    }
}
impl FromLeBytes<2> for u16 {
    fn from_bytes(bytes: [u8; 2]) -> Self {
        u16::from_le_bytes(bytes)
    }
}
impl FromLeBytes<2> for i16 {
    fn from_bytes(bytes: [u8; 2]) -> Self {
        i16::from_le_bytes(bytes)
    }
}
pub struct Reader<T>
where
    T: Read,
{
    reader: T,
}

impl<T> Reader<T>
where
    T: Read,
{
    pub fn new(reader: T) -> Self
    where
        T: Read,
    {
        Self { reader }
    }
    pub fn read(&mut self, len: usize) -> Option<Vec<u8>> {
        let mut vec = vec![0u8; len];
        match self.reader.read_exact(vec.as_mut_slice()) {
            Ok(_) => Some(vec),
            Err(_) => None,
        }
    }
    pub fn check_header(&mut self, header: &str) -> Result<bool, String> {
        match self.read(header.len()) {
            Some(vec) => Ok(vec == header.as_bytes()),
            None => Err("Could not read to check header".to_string()),
        }
    }
    pub fn riff_skip_to_header(&mut self, header: &str) -> Result<bool, String> {
        let mut length;
        loop {
            match self.check_header(header) {
                Ok(v) => {
                    if v {
                        return Ok(true);
                    }
                }
                Err(msg) => return Err(msg + "\nCould not skip to header: " + header),
            }
            length = self.read_type::<u32, 4>().unwrap();

            if self.read(length as usize).is_none() {
                return Err("Error reading chunk".to_string());
            }
        }
    }
    pub fn read_type<I, const N: usize>(&mut self) -> Option<I>
    where
        I: FromLeBytes<N>,
    {
        let mut buf = [0u8; N];
        match self.reader.read_exact(&mut buf) {
            Ok(_) => Some(<I>::from_bytes(buf)),
            Err(_) => None,
        }
    }
}
