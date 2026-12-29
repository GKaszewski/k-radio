use bytes::{BufMut, Bytes, BytesMut};

const BLOCK_UNIT: usize = 16;
const LONGEST_TITLE: usize = 4_000;

pub struct IcyWeaver {
    every: usize,
    left: usize,
    sent: Option<String>,
}

impl IcyWeaver {
    pub fn new(every: usize) -> Self {
        Self {
            every,
            left: every,
            sent: None,
        }
    }

    pub fn weave(&mut self, mut audio: Bytes, title: &str) -> Bytes {
        let mut woven = BytesMut::with_capacity(audio.len() + BLOCK_UNIT);
        while audio.len() >= self.left {
            woven.put(audio.split_to(self.left));
            self.put_title(&mut woven, title);
            self.left = self.every;
        }
        self.left -= audio.len();
        woven.put(audio);
        woven.freeze()
    }

    fn put_title(&mut self, woven: &mut BytesMut, title: &str) {
        if self.sent.as_deref() == Some(title) {
            woven.put_u8(0);
            return;
        }

        let shortened = &title[..title.floor_char_boundary(LONGEST_TITLE)];
        let block = format!("StreamTitle='{}';", shortened.replace("';", "' ;"));
        let units = block.len().div_ceil(BLOCK_UNIT);
        woven.put_u8(u8::try_from(units).unwrap_or(0));
        if units <= usize::from(u8::MAX) {
            woven.put(block.as_bytes());
            woven.put_bytes(0, units * BLOCK_UNIT - block.len());
        }
        self.sent = Some(title.to_string());
    }
}
