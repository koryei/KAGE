pub const NAME: &str = "kage-assets";

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-assets");
    }
}
