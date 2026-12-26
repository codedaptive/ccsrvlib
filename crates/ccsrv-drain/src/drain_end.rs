#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainEnd {
    Drained,
    Cancelled,
    Cut,
}
