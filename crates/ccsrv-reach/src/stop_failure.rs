use super::StopWhy;

#[derive(Debug)]
pub struct StopFailure {
    pub label: &'static str,
    pub why: StopWhy,
}
