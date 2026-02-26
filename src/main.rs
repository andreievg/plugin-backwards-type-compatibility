use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Deserialize, Serialize, TS, PartialEq)]
pub struct MyStruct {
    pub something: Option<String>,
    pub something_else: Option<i32>,
    pub name_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, TS, PartialEq)]
pub struct MyStructWrapper {
    #[serde(flatten)]
    inner: MyStruct,
    pub name_link_id: Option<String>,
}

impl From<MyStructWrapper> for MyStruct {
    fn from(wrapper: MyStructWrapper) -> Self {
        MyStruct {
            name_id: wrapper
                .name_link_id
                .clone()
                .unwrap_or_else(|| wrapper.inner.name_id.clone()),
            ..wrapper.inner
        }
    }
}

impl From<MyStruct> for MyStructWrapper {
    fn from(inner: MyStruct) -> Self {
        MyStructWrapper {
            name_link_id: Some(inner.name_id.clone()),
            inner,
        }
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    // We want existing plugins to still have name_link_id usable
    // And new plugins to use name_id
    // Transitioning plugins can use name_id
    // This way at least the type safety will be maintained for older plugins

    // Expecting plugin to never make the type itself, and to alway pass destructure/restructure the type, so name_id will always be present as it was passed to the plugin

    #[test]
    fn ts_type_has_both_name_link_id_and_name_id() {
        let ts_type = MyStructWrapper::decl();
        assert!(
            ts_type.contains("name_link_id"),
            "TS type should contain name_link_id for backwards compatibility, got: {ts_type}"
        );
        assert!(
            ts_type.contains("name_id"),
            "TS type should contain name_id, got: {ts_type}"
        );
    }

    #[test]
    fn serialize_outputs_both_name_link_id_and_name_id() {
        let my_struct: MyStructWrapper = MyStruct {
            name_id: "abc123".to_string(),
            something: Some("yow".to_string()),
            something_else: Some(32),
        }
        .into();
        let json = serde_json::to_value(&my_struct).unwrap();

        assert_eq!(
            json.get("name_id").and_then(|v| v.as_str()),
            Some("abc123"),
            "Should serialize name_id"
        );
        assert_eq!(
            json.get("name_link_id").and_then(|v| v.as_str()),
            Some("abc123"),
            "Should also serialize name_link_id for backwards compatibility"
        );
    }

    #[test]
    fn deserialize_from_name_id() {
        let json = r#"{"name_id": "abc123"}"#;
        let result: MyStruct = serde_json::from_str::<MyStructWrapper>(json)
            .unwrap()
            .into();

        assert_eq!(result.name_id, "abc123");
    }

    #[test]
    fn deserialize_from_both_would_use_name_link_id() {
        let json = r#"{"name_id": "new_value", "name_link_id": "old_value"}"#;
        let result: MyStruct = serde_json::from_str::<MyStructWrapper>(json)
            .unwrap()
            .into();
        assert_eq!(
            result.name_id, "old_value",
            "When both are present, name_id should take precedence"
        );
    }
}
