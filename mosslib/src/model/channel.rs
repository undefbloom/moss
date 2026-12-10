#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Release,
    Snapshot,
    Beta,
    Alpha,
    Stable,
    Unstable,
}
