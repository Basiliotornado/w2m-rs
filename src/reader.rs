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
    // fn check_header(&mut self, header: &[u8]) -> bool {
    //     return self.read(header.len()) == header;
    // }
    pub fn check_header(&mut self, header: &str) -> Option<bool> {
        match self.read(header.len()) {
            Some(vec) => Some(vec == header.as_bytes()),
            None => None,
        }
    }
    pub fn skip_to_header(&mut self, header: &str) -> Option<bool> {
        let mut length;
        loop {
            if self.check_header(header).unwrap() {
                return Some(true);
            }
            length = self.read_type::<u32, 4>().unwrap();
            self.read(length as usize).unwrap();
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
