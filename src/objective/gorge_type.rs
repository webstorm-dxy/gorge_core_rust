#[cfg(feature = "csharp-support")]
use std::sync::Arc;
use std::{hash::DefaultHasher, hash::Hash, hash::Hasher};

use once_cell::sync::Lazy;

use crate::objective::basic_type::BasicType;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GorgeType {
    full_name: Option<String>,
    basic_type: BasicType,
    class_name: Option<String>,
    namespace_name: Option<String>,
    is_generics: bool,
    sub_types: Vec<GorgeType>,
}

impl GorgeType {
    pub fn new(
        basic_type: BasicType,
        class_name: Option<String>,
        namespace_name: Option<String>,
        is_generics: bool,
        sub_types: Vec<GorgeType>,
    ) -> Self {
        Self {
            full_name: None,
            basic_type,
            class_name,
            namespace_name,
            is_generics,
            sub_types,
        }
    }
    /// # 未使用feature标记的函数不提供给C#使用
    /// 这里使用只能原生使用，不提供ffi的功能，要把ffi的功能包装在udl里面
    pub fn add_sub_type(&mut self, sub_type: GorgeType) -> &mut Self {
        self.sub_types.push(sub_type);
        self
    }

    pub fn build(&self) -> &Self {
        self
    }

    pub fn get_full_name(&self) -> Option<String> {
        self.full_name.clone()
    }

    //is_generics_instance在rust里可以不用手动实现，直接derive PartialEq即可
    //equals函数同理

    //但要提供给C#使用的话，需要在udl里实现
    #[cfg(feature = "csharp-support")]
    pub fn is_generics_instance(&self, other: Arc<GorgeType>) -> bool {
        self == other.as_ref()
    }

    #[cfg(feature = "csharp-support")]
    pub fn equals(&self, other: Arc<GorgeType>) -> bool {
        self == other.as_ref()
    }
    #[cfg(any(feature = "csharp-support", feature = "native"))]
    pub fn get_hash_code(&self) -> u64 {
        let mut hasher = DefaultHasher::new();

        // 注意：不包含 sub_types，与 C# 代码一致
        self.basic_type.hash(&mut hasher);
        self.class_name.hash(&mut hasher);
        self.namespace_name.hash(&mut hasher);

        hasher.finish()
    }

    pub const INT: Lazy<GorgeType> =
        Lazy::new(|| GorgeType::new(BasicType::Int, None, None, false, Vec::new()));
    pub const FLOAT: Lazy<GorgeType> =
        Lazy::new(|| GorgeType::new(BasicType::Float, None, None, false, Vec::new()));
    pub const BOOL: Lazy<GorgeType> =
        Lazy::new(|| GorgeType::new(BasicType::Bool, None, None, false, Vec::new()));
    pub const STRING: Lazy<GorgeType> =
        Lazy::new(|| GorgeType::new(BasicType::String, None, None, false, Vec::new()));

    pub const INT_ARRAY: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("IntArray", "Gorge")
    });

    pub const FLOAT_ARRAY: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("FloatArray", "Gorge")
    });

    pub const BOOL_ARRAY: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("BoolArray", "Gorge")
    });

    pub const STRING_ARRAY: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("StringArray", "Gorge")
    });

    pub fn object_array(item_type: GorgeType) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some("ObjectArray".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![item_type]
        )
    }

    pub const INT_LIST: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("IntList", "Gorge")
    });

    pub const FLOAT_LIST: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("FloatList", "Gorge")
    });

    pub const BOOL_LIST: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("BoolList", "Gorge")
    });

    pub const STRING_LIST: Lazy<GorgeType> = Lazy::new(|| {
        GorgeType::object("StringList", "Gorge")
    });

    pub fn object_list(item_type: GorgeType) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some("ObjectList".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![item_type]
        )
    }


    pub fn object(class_name: &str, namespace_name: &str) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some(class_name.to_string()),
            Some(namespace_name.to_string()),
            false,
            Vec::new(),
        )
    }

    pub fn injector(injected_class: GorgeType) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some("Injector".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![injected_class]
        )
    }

    pub fn generics(class_name: &str) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some(class_name.to_string()),
            None,
            true,
            Vec::new(),
        )
    }

    pub fn interface(interface_name: &str, namespace_name: Option<&str>) -> Self {
        GorgeType::new(
            BasicType::Interface,
            Some(interface_name.to_string()),
            namespace_name.map(|s| s.to_string()),
            false,
            Vec::new(),
        )
    }

    pub fn delegate(return_type: GorgeType) -> Self {
        GorgeType::new(
            BasicType::Delegate,
            Some("Delegate".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![return_type]
        )
    }

    pub fn add_parameter_type(&mut self, param_type: GorgeType) -> &mut Self {
        self.sub_types.push(param_type);
        self
    }

    pub fn create_generics_instance_type(&mut self) -> Result<&mut Self,()> {
        if self.is_generics {
            panic!("不能直接填充泛型类本身")
        }
    

        Ok(self)
    }

}
