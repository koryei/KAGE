pub const NAME: &str = "kage-core";

pub mod transform;

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-core");
    }
}
