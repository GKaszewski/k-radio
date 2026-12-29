pub trait RandomPort: Send + Sync {
    fn below(&self, upper: usize) -> usize;
}
