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

    #[test]
    fn test_display_basic_types() {
        // Test basic types
        assert_eq!(GorgeType::new(BasicType::Int, None, None, false, Vec::new()).to_string(), "int");
        assert_eq!(GorgeType::new(BasicType::Float, None, None, false, Vec::new()).to_string(), "float");
        assert_eq!(GorgeType::new(BasicType::Bool, None, None, false, Vec::new()).to_string(), "bool");
        assert_eq!(GorgeType::new(BasicType::String, None, None, false, Vec::new()).to_string(), "string");
    }

    #[test]
    fn test_display_object_with_namespace() {
        // Test Object with namespace
        let obj = GorgeType::new(
            BasicType::Object,
            Some("MyClass".to_string()),
            Some("MyNamespace".to_string()),
            false,
            Vec::new()
        );
        assert_eq!(obj.to_string(), "MyNamespace.MyClass");
    }

    #[test]
    fn test_display_object_with_subtypes() {
        // Test Object with subtypes (generics)
        let obj = GorgeType::new(
            BasicType::Object,
            Some("List".to_string()),
            Some("System".to_string()),
            true,
            vec![
                GorgeType::new(BasicType::Int, None, None, false, Vec::new()),
                GorgeType::new(BasicType::String, None, None, false, Vec::new())
            ]
        );
        assert_eq!(obj.to_string(), "System.List(int,string)");
    }

    #[test]
    fn test_display_enum() {
        // Test Enum
        let enum_type = GorgeType::new(
            BasicType::Enum,
            Some("MyEnum".to_string()),
            Some("MyNamespace".to_string()),
            false,
            Vec::new()
        );
        assert_eq!(enum_type.to_string(), "MyNamespace.MyEnum(Enum)");
    }

    #[test]
    fn test_display_interface() {
        // Test Interface
        let iface = GorgeType::new(
            BasicType::Interface,
            Some("MyInterface".to_string()),
            Some("MyNamespace".to_string()),
            false,
            Vec::new()
        );
        assert_eq!(iface.to_string(), "MyNamespace.MyInterface(Interface)");
    }

    #[test]
    fn test_display_delegate() {
        // Test Delegate with return type and parameters
        let delegate = GorgeType::new(
            BasicType::Delegate,
            Some("Delegate".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![
                GorgeType::new(BasicType::Int, None, None, false, Vec::new()),  // return type
                GorgeType::new(BasicType::String, None, None, false, Vec::new()),  // param 1
                GorgeType::new(BasicType::Bool, None, None, false, Vec::new())   // param 2
            ]
        );
        assert_eq!(delegate.to_string(), "delegate:int(string,bool)");
    }

    #[test]
    fn test_display_delegate_empty() {
        // Test Delegate with no subtypes (should return Void)
        let delegate = GorgeType::new(
            BasicType::Delegate,
            Some("Delegate".to_string()),
            Some("Gorge".to_string()),
            true,
            Vec::new()
        );
        assert_eq!(delegate.to_string(), "delegate:Void()");
    }
}
