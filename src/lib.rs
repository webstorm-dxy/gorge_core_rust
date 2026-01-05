mod objective;

use objective::gorge_type::*;
use objective::basic_type::*;
uniffi::include_scaffolding!("gorge_core");

#[cfg(test)]
mod test {
    use crate::objective::basic_type::BasicType;
    use crate::objective::gorge_type::GorgeType;

    #[cfg(feature = "native")]
    #[test]
    fn test_gorge_type_constructor() {
        let gorge_type = GorgeType::new(
            BasicType::Int,
            Option::from(String::from("class")),
            Option::from(String::from("namespace")),
            false,
            vec![
                GorgeType::new(
                    BasicType::Int,
                    Option::from(String::from("class")),
                    Option::from(String::from("namespace")),
                    false,
                    Vec::new()
                )
            ]
        );
    }
}
