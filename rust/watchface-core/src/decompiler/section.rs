use crate::array_utils::ByteArrayExt;

pub struct SectionIter<'a> {
    data: &'a [u8],
    count: usize,
    index: usize,
    ptr: usize,
}

impl<'a> SectionIter<'a> {
    pub fn new(data: &'a [u8], offset: usize) -> Self {
        Self {
            data,
            count: data.get_dword(offset, false) as usize,
            index: 0,
            ptr: data.get_dword(offset + 4, false) as usize,
        }
    }
}

impl<'a> Iterator for SectionIter<'a> {
    type Item = (u32, usize, &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.count { return None; }

        let id = self.data.get_dword(self.ptr, false);
        let item_ptr = self.data.get_dword(self.ptr + 8, false) as usize;
        let item_size = self.data.get_dword(self.ptr + 12, false) as usize;
        let item_data = self.data.get_slice(item_ptr, item_size);

        self.ptr += 16;
        self.index += 1;

        Some((id, item_ptr, item_data))
    }
}