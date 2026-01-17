#[cfg(feature = "csharp-support")]
use std::sync::Arc;
use std::{
    fmt,
    hash::{DefaultHasher, Hash, Hasher},
};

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

    pub const INT_ARRAY: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("IntArray", "Gorge"));

    pub const FLOAT_ARRAY: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("FloatArray", "Gorge"));

    pub const BOOL_ARRAY: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("BoolArray", "Gorge"));

    pub const STRING_ARRAY: Lazy<GorgeType> =
        Lazy::new(|| GorgeType::object("StringArray", "Gorge"));

    pub fn object_array(item_type: GorgeType) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some("ObjectArray".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![item_type],
        )
    }

    pub const INT_LIST: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("IntList", "Gorge"));

    pub const FLOAT_LIST: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("FloatList", "Gorge"));

    pub const BOOL_LIST: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("BoolList", "Gorge"));

    pub const STRING_LIST: Lazy<GorgeType> = Lazy::new(|| GorgeType::object("StringList", "Gorge"));

    pub fn object_list(item_type: GorgeType) -> Self {
        GorgeType::new(
            BasicType::Object,
            Some("ObjectList".to_string()),
            Some("Gorge".to_string()),
            true,
            vec![item_type],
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
            vec![injected_class],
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
            vec![return_type],
        )
    }

    pub fn create_generics_instance_type(
        &mut self,
        types: Vec<GorgeType>,
    ) -> Result<GorgeType, ()> {
        if self.is_generics {
            panic!("不能直接填充泛型类本身")
        }
        let mut sub_types: Vec<GorgeType> = Vec::with_capacity(self.sub_types.len());
        let mut j = 0;

        for i in 0..sub_types.len() {
            let sub_type = &sub_types[i];

            if sub_type.is_generics {
                sub_types[i] = types[i].clone();
                j += 1;
            } else {
                sub_types[i] = self.sub_types[i].clone();
            }
        }

        Ok(GorgeType::new(
            self.basic_type.clone(),
            self.class_name.clone(),
            self.namespace_name.clone(),
            false,
            sub_types,
        ))
    }

    pub fn hardcode_type(&self) -> String {
        match &self.basic_type {
            BasicType::Int => "int".to_string(),
            BasicType::Float => "float".to_string(),
            BasicType::Bool => "bool".to_string(),
            BasicType::String => "string".to_string(),
            BasicType::Enum => self.get_full_name().expect("FullName is empty"),
            BasicType::Object => match self.get_full_name().expect("FullName is empty").as_str() {
                "Gorge.Injector" => format!(
                    "{}^",
                    self.sub_types[0]
                        .get_full_name()
                        .expect("FullName is empty")
                ),
                "Gorge.IntArray" => "int[]".to_string(),
                "Gorge.StringArray" => "string[]".to_string(),
                "Gorge.ObjectArray" => format!("{}[]", self.sub_types[0].hardcode_type()),
                _ => self.get_full_name().expect("FullName is empty"),
            },
            BasicType::Interface => self.get_full_name().expect("FullName is empty"),
            BasicType::Delegate => format!("类型{}暂不支持硬编码", self),
            _ => format!("类型{}无法生成硬编码", self),
        }
    }
}

impl fmt::Display for GorgeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let namespace_part = match &self.namespace_name {
            Some(ns) => format!("{}.", ns),
            None => String::new(),
        };

        let full_name = || -> String {
            match &self.class_name {
                Some(cls) => format!("{}{}", namespace_part, cls),
                None => namespace_part,
            }
        };

        match &self.basic_type {
            BasicType::Int => write!(f, "int"),
            BasicType::Float => write!(f, "float"),
            BasicType::Bool => write!(f, "bool"),
            BasicType::Enum => write!(f, "{}(Enum)", full_name()),
            BasicType::String => write!(f, "string"),
            BasicType::Object => {
                if self.sub_types.is_empty() {
                    write!(f, "{}", full_name())
                } else {
                    let sub_types_str: Vec<String> =
                        self.sub_types.iter().map(|t| t.to_string()).collect();
                    write!(f, "{}({})", full_name(), sub_types_str.join(","))
                }
            }
            BasicType::Interface => write!(f, "{}(Interface)", full_name()),
            BasicType::Delegate => {
                if self.sub_types.is_empty() {
                    write!(f, "delegate:Void()")
                } else {
                    let return_type = self.sub_types[0].to_string();
                    let params: Vec<String> = self
                        .sub_types
                        .iter()
                        .skip(1)
                        .map(|t| t.to_string())
                        .collect();
                    write!(f, "delegate:{}({})", return_type, params.join(","))
                }
            }
        }
    }
}
