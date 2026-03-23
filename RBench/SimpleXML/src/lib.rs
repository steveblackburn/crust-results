#[derive(Debug)]
pub struct XMLElement {
    pub tag_name: String,
    pub value: String,
    pub children: Vec<XMLElement>,
}

impl XMLElement {
    pub fn new(tag_name: String, value: String) -> Self {
        XMLElement {
            tag_name,
            value,
            children: Vec::new(),
        }
    }
}

pub mod parser;