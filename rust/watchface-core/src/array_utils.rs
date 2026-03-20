pub trait ByteArrayExt {
    fn get_byte(&self, offset: usize) -> u8;
    fn get_word(&self, offset: usize, big_endian: bool) -> u16;
    fn get_dword(&self, offset: usize, big_endian: bool) -> u32;
    fn get_utf8_string(&self, offset: usize, len: usize) -> String;
    fn get_c_string(&self, offset: usize) -> String;
    fn get_slice(&self, offset: usize, length: usize) -> &[u8];
}

impl ByteArrayExt for [u8] {
    fn get_byte(&self, offset: usize) -> u8 {
        self.get(offset).copied().unwrap_or(0)
    }

    fn get_word(&self, offset: usize, be: bool) -> u16 {
        let Some(bytes) = self.get(offset..offset + 2) else { return 0 };
        if be { u16::from_be_bytes(bytes.try_into().unwrap()) } else { u16::from_le_bytes(bytes.try_into().unwrap()) }
    }

    fn get_dword(&self, offset: usize, be: bool) -> u32 {
        let Some(bytes) = self.get(offset..offset + 4) else { return 0 };
        if be { u32::from_be_bytes(bytes.try_into().unwrap()) } else { u32::from_le_bytes(bytes.try_into().unwrap()) }
    }

    fn get_utf8_string(&self, offset: usize, len: usize) -> String {
        let slice = self.get_slice(offset, len);
        String::from_utf8_lossy(slice).trim_matches('\0').to_string()
    }

    fn get_c_string(&self, offset: usize) -> String {
        let mut len = 0;
        while offset + len < self.len() && self[offset + len] != 0 { len += 1; }
        self.get_utf8_string(offset, len)
    }

    fn get_slice(&self, offset: usize, length: usize) -> &[u8] {
        self.get(offset..offset + length).unwrap_or(&[])
    }
}
