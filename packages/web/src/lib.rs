pub const NAME: &str = "kage-web";

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn walking_hides_only_vehicle_instruments() {
        let style = include_str!("app/foot.rs")
            .split_once("body[data-foot]")
            .unwrap()
            .1;
        let (selector, rule) = style.split_once('{').unwrap();
        assert_eq!(selector.trim(), ":is(#meter,#flight)");
        assert!(rule.starts_with("display:none"));
    }

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-web");
    }
}
