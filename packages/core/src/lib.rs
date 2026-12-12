pub const NAME: &str = "kage-core";

pub mod fixed_step;
pub mod mesh;
pub mod sim;
pub mod transform;

#[cfg(test)]
mod tests {
    use super::NAME;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-core");
    }
}
