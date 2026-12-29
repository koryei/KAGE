pub const NAME: &str = "kage-physics";

pub mod aircraft;
pub mod jet;
pub mod vehicle;
pub mod walker;

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-physics");
    }
}
