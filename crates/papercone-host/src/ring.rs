use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

pub struct SpscRing {
    buffer: Vec<AtomicU32>,
    read: AtomicUsize,
    write: AtomicUsize,
}

impl SpscRing {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(2);
        let mut buffer = Vec::with_capacity(capacity);
        buffer.resize_with(capacity, || AtomicU32::new(0.0_f32.to_bits()));
        Self {
            buffer,
            read: AtomicUsize::new(0),
            write: AtomicUsize::new(0),
        }
    }

    pub fn push(&self, value: f32) -> bool {
        let write = self.write.load(Ordering::Relaxed);
        let read = self.read.load(Ordering::Acquire);
        let next_write = self.next(write);

        if next_write == read {
            return false;
        }

        self.buffer[write].store(value.to_bits(), Ordering::Relaxed);
        self.write.store(next_write, Ordering::Release);
        true
    }

    pub fn pop(&self) -> Option<f32> {
        let read = self.read.load(Ordering::Relaxed);
        let write = self.write.load(Ordering::Acquire);

        if read == write {
            return None;
        }

        let bits = self.buffer[read].load(Ordering::Relaxed);
        self.read.store(self.next(read), Ordering::Release);
        Some(f32::from_bits(bits))
    }

    fn next(&self, index: usize) -> usize {
        let next = index + 1;
        if next == self.buffer.len() {
            0
        } else {
            next
        }
    }
}
