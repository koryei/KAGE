pub const NAME: &str = "kage-physics";

pub mod aircraft;
pub mod vehicle;

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-physics");
    }
}
