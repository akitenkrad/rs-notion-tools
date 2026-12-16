use crate::structs::common::*;
use fxhash::FxHashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Rollup {
    #[serde(rename = "type", default = "String::new")]
    pub type_name: String,
    #[serde(default = "Option::default")]
    pub array: Option<Vec<PageProperty>>,
    #[serde(default = "Option::default")]
    pub date: Option<Date>,
    #[serde(default = "Option::default")]
    pub incomplete: Option<bool>,
    #[serde(default = "Option::default")]
    pub number: Option<f64>,
    #[serde(default = "Option::default")]
    pub unsupported: Option<String>,
    #[serde(default = "Option::default")]
    pub function: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PageProperty {
    // properties
    #[serde(default = "String::new", skip_serializing)]
    pub id: String,
    #[serde(default = "String::new", skip_serializing)]
    pub name: String,
    #[serde(rename = "type", default = "String::new", skip_serializing)]
    pub type_name: String,
    #[serde(default = "Option::default", skip_serializing)]
    pub created_by: Option<User>,
    #[serde(default = "Option::default", skip_serializing)]
    pub created_time: Option<String>,
    #[serde(default = "Option::default", skip_serializing)]
    pub last_edited_by: Option<User>,
    #[serde(default = "Option::default", skip_serializing)]
    pub last_edited_time: Option<String>,

    // fields
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub checkbox: Option<bool>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub date: Option<Date>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub email: Option<Email>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<File>>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub formula: Option<Formula>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub multi_select: Option<Vec<SelectOption>>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub number: Option<f64>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub people: Option<Vec<User>>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<PhoneNumber>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub relation: Option<Vec<Relation>>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub rich_text: Option<Vec<RichText>>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub rollup: Option<Rollup>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub select: Option<SelectOption>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub status: Option<SelectOption>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub title: Option<Vec<RichText>>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default = "Option::default", skip_serializing_if = "Option::is_none")]
    pub unique_id: Option<UniqueId>,
}

impl PageProperty {
    pub fn checkbox(value: bool) -> Self {
        PageProperty {
            type_name: "checkbox".to_string(),
            checkbox: Some(value),
            ..Default::default()
        }
    }

    pub fn date(value: String) -> Self {
        PageProperty {
            type_name: "date".to_string(),
            date: Some(Date { start: value }),
            ..Default::default()
        }
    }

    pub fn email(value: String) -> Self {
        PageProperty {
            type_name: "email".to_string(),
            email: Some(Email { email: value }),
            ..Default::default()
        }
    }

    pub fn multi_select(value: Vec<String>) -> Self {
        PageProperty {
            type_name: "multi_select".to_string(),
            multi_select: Some(
                value
                    .into_iter()
                    .map(|item| SelectOption::new(item, Color::Default))
                    .collect(),
            ),
            ..Default::default()
        }
    }

    pub fn number(value: f64) -> Self {
        PageProperty {
            type_name: "number".to_string(),
            number: Some(value),
            ..Default::default()
        }
    }

    pub fn phone_number(value: String) -> Self {
        PageProperty {
            type_name: "phone_number".to_string(),
            phone_number: Some(PhoneNumber {
                phone_number: value,
            }),
            ..Default::default()
        }
    }

    pub fn relation(value: Vec<String>) -> Self {
        PageProperty {
            type_name: "relation".to_string(),
            relation: Some(value.into_iter().map(|id| Relation { id }).collect()),
            ..Default::default()
        }
    }

    pub fn rich_text(value: Vec<RichText>) -> Self {
        PageProperty {
            type_name: "rich_text".to_string(),
            rich_text: Some(value),
            ..Default::default()
        }
    }

    pub fn select(value: String) -> Self {
        PageProperty {
            type_name: "select".to_string(),
            select: Some(SelectOption::new(value, Color::Default)),
            ..Default::default()
        }
    }

    pub fn status(value: String) -> Self {
        PageProperty {
            type_name: "status".to_string(),
            status: Some(SelectOption::new(value, Color::Default)),
            ..Default::default()
        }
    }
    pub fn title(value: RichText) -> Self {
        PageProperty {
            type_name: "title".to_string(),
            title: Some(vec![value]),
            ..Default::default()
        }
    }
    pub fn url(value: String) -> Self {
        PageProperty {
            type_name: "url".to_string(),
            url: Some(value),
            ..Default::default()
        }
    }

    pub fn get_value(&self) -> String {
        match &self.type_name[..] {
            "checkbox" => {
                if let Some(value) = &self.checkbox {
                    return value.to_string();
                }
            }
            "date" => {
                if let Some(value) = &self.date {
                    return value.start.to_string();
                }
            }
            "email" => {
                if let Some(value) = &self.email {
                    return value.email.to_string();
                }
            }
            "multi_select" => {
                if let Some(value) = &self.multi_select {
                    let mut values = Vec::new();
                    value.iter().for_each(|v| {
                        values.push(v.name.to_string());
                    });
                    return values.join(", ");
                }
            }
            "number" => {
                if let Some(value) = &self.number {
                    return value.to_string();
                }
            }
            "phone_number" => {
                if let Some(value) = &self.phone_number {
                    return value.phone_number.to_string();
                }
            }
            "relation" => {
                if let Some(value) = &self.relation {
                    let mut values = Vec::new();
                    value.iter().for_each(|v| {
                        values.push(v.id.to_string());
                    });
                    return values.join(", ");
                }
            }
            "rich_text" => {
                if let Some(value) = &self.rich_text {
                    let mut values = Vec::new();
                    value.iter().for_each(|v| {
                        values.push(v.plain_text.to_string());
                    });
                    return values.join(", ");
                }
            }
            "select" => {
                if let Some(value) = &self.select {
                    return value.name.to_string();
                }
            }
            "status" => {
                if let Some(value) = &self.status {
                    return value.name.to_string();
                }
            }
            "title" => {
                if let Some(value) = &self.title {
                    let mut values = Vec::new();
                    value.iter().for_each(|v| {
                        values.push(v.plain_text.to_string());
                    });
                    return values.join(", ");
                }
            }
            "url" => {
                if let Some(value) = &self.url {
                    return value.to_string();
                }
            }
            _ => {}
        }
        "".to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page {
    #[serde(default = "Parent::default")]
    pub parent: Parent,
    #[serde(default = "FxHashMap::default")]
    pub properties: FxHashMap<String, PageProperty>,
    #[serde(default = "String::new", skip_serializing)]
    pub object: String,
    #[serde(default = "String::new", skip_serializing)]
    pub id: String,
    #[serde(default = "String::new", skip_serializing)]
    pub created_time: String,
    #[serde(default = "String::new", skip_serializing)]
    pub last_edited_time: String,
    #[serde(default = "User::default", skip_serializing)]
    pub created_by: User,
    #[serde(default = "User::default", skip_serializing)]
    pub last_edited_by: User,
    #[serde(default = "bool::default", skip_serializing)]
    pub in_trash: bool,
    #[serde(default = "Option::default", skip_serializing)]
    pub next_cursor: Option<String>,
    #[serde(default = "bool::default", skip_serializing)]
    pub has_more: bool,
    #[serde(rename = "type", default = "String::new", skip_serializing)]
    pub type_name: String,
    #[serde(default = "u32::default", skip_serializing)]
    pub status: u32,
    #[serde(default = "String::new", skip_serializing)]
    pub code: String,
    #[serde(default = "String::new", skip_serializing)]
    pub message: String,
}

impl Default for Page {
    fn default() -> Self {
        Page {
            parent: Parent {
                type_name: ParentType::DataSource,
                database_id: None,
                data_source_id: None,
                page_id: None,
                workspace_id: None,
                block_id: None,
            },
            properties: FxHashMap::default(),
            object: "page".to_string(),
            id: "".to_string(),
            created_time: "".to_string(),
            last_edited_time: "".to_string(),
            created_by: User::default(),
            last_edited_by: User::default(),
            in_trash: false,
            next_cursor: None,
            has_more: false,
            type_name: "page".to_string(),
            status: 200,
            code: "".to_string(),
            message: "".to_string(),
        }
    }
}

impl Page {
    pub fn from_properties(properties: FxHashMap<String, PageProperty>) -> Self {
        Page {
            properties,
            ..Default::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageResponse {
    #[serde(default = "String::new")]
    pub object: String,
    #[serde(rename = "type", default = "Option::default")]
    pub type_name: Option<String>,
    #[serde(default = "u32::default")]
    pub status: u32,
    #[serde(default = "String::new")]
    pub code: String,
    #[serde(default = "String::new")]
    pub message: String,
    #[serde(default = "Vec::new")]
    pub results: Vec<Page>,
    #[serde(default = "Option::default")]
    pub has_more: Option<bool>,
    #[serde(default = "Option::default")]
    pub next_cursor: Option<String>,
}
