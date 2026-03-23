use crate::XMLElement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XMLTokenType {
    BeginOpenTag = 0,
    BeginCloseTag,
    EndTag,
    Text = 3,
}

#[derive(Debug)]
pub struct XMLToken {
    pub token_type: XMLTokenType,
    pub data: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseState {
    State1 = 0,
    State2,
    State3,
    State4,
    State5,
    State6,
    State7,
    State8,
    StateError,
}

const STATE_TRANSLATE: [[ParseState; 4]; 8] = [
    // BeginOpenTag, BeginCloseTag, EndTag, Text
    [ParseState::State2, ParseState::StateError, ParseState::StateError, ParseState::StateError], // State1
    [ParseState::StateError, ParseState::StateError, ParseState::StateError, ParseState::State3], // State2
    [ParseState::StateError, ParseState::StateError, ParseState::State4, ParseState::StateError], // State3
    [ParseState::State2, ParseState::StateError, ParseState::StateError, ParseState::State5], // State4
    [ParseState::StateError, ParseState::State6, ParseState::StateError, ParseState::StateError], // State5
    [ParseState::StateError, ParseState::StateError, ParseState::StateError, ParseState::State7], // State6
    [ParseState::StateError, ParseState::StateError, ParseState::State8, ParseState::StateError], // State7
    [ParseState::State2, ParseState::State6, ParseState::StateError, ParseState::StateError], // State8
];

pub struct XMLParser {
    input: String,
    pos: usize,
    depth: i32,
    state: ParseState,
    tag_stack: Vec<String>,
    value_stack: Vec<Option<String>>,
    element_stack: Vec<StackElement>,
}

#[derive(Debug)]
struct StackElement {
    element: XMLElement,
    depth: i32,
}

impl XMLParser {
    pub fn new(input: &str) -> Self {
        XMLParser {
            input: input.to_string(),
            pos: 0,
            depth: 0,
            state: ParseState::State1,
            tag_stack: Vec::new(),
            value_stack: Vec::new(),
            element_stack: Vec::new(),
        }
    }

    fn get_text_token(&self, from: usize, to: usize) -> XMLToken {
        let text = &self.input[from..=to];
        let trimmed = text.trim();
        if trimmed.is_empty() {
            XMLToken {
                token_type: XMLTokenType::Text,
                data: None,
            }
        } else {
            XMLToken {
                token_type: XMLTokenType::Text,
                data: Some(trimmed.to_string()),
            }
        }
    }

    pub fn get_next_token(&mut self) -> Option<XMLToken> {
        let length = self.input.len();
        if self.pos >= length {
            return None;
        }

        let begin_pos = self.pos;
        let bytes = self.input.as_bytes();

        while self.pos < length {
            let ch = bytes[self.pos] as char;
            self.pos += 1;

            match ch {
                '<' => {
                    if self.pos > begin_pos + 1 {
                        self.pos -= 1;
                        return Some(self.get_text_token(begin_pos, self.pos - 1));
                    } else {
                        let next_char = if self.pos < length { bytes[self.pos] as char } else { '\0' };
                        if next_char == '/' {
                            self.pos += 1;
                            return Some(XMLToken {
                                token_type: XMLTokenType::BeginCloseTag,
                                data: None,
                            });
                        } else {
                            return Some(XMLToken {
                                token_type: XMLTokenType::BeginOpenTag,
                                data: None,
                            });
                        }
                    }
                }
                '>' => {
                    if self.pos > begin_pos + 1 {
                        self.pos -= 1;
                        return Some(self.get_text_token(begin_pos, self.pos - 1));
                    } else {
                        return Some(XMLToken {
                            token_type: XMLTokenType::EndTag,
                            data: None,
                        });
                    }
                }
                _ => {}
            }
        }

        Some(self.get_text_token(begin_pos, self.pos - 1))
    }

    pub fn parse(&mut self) -> Option<XMLElement> {
        while let Some(token) = self.get_next_token() {
            if token.token_type == XMLTokenType::Text && token.data.is_none() {
                continue;
            }

            let token_idx = token.token_type as usize;
            let current_state_idx = self.state as usize;
            let next_state = STATE_TRANSLATE[current_state_idx][token_idx];

            if next_state != ParseState::StateError {
                match self.state {
                    ParseState::State1 => {}
                    ParseState::State2 => {
                        if token.token_type == XMLTokenType::Text {
                            if let Some(data) = token.data.clone() {
                                self.tag_stack.push(data);
                                self.depth += 1;
                            }
                        }
                    }
                    ParseState::State3 => {}
                    ParseState::State4 => {
                        self.value_stack.push(token.data.clone());
                    }
                    ParseState::State5 => {}
                    ParseState::State6 => {
                        if token.token_type == XMLTokenType::Text {
                            if let Some(data) = &token.data {
                                if let Some(top_tag) = self.tag_stack.last() {
                                    assert_eq!(data, top_tag, "error while parsing: tag mismatch");
                                }
                            }
                        }
                    }
                    ParseState::State7 => {
                        if token.token_type == XMLTokenType::EndTag {
                            let current_tag = self.tag_stack.pop().unwrap();
                            let current_value = self.value_stack.pop().unwrap().unwrap_or_default();
                            let length = self.element_stack.len();
                            self.depth -= 1;

                            let mut current = XMLElement::new(current_tag, current_value);
                            let target_depth = self.depth;

                            let mut i = length;
                            while i > 0 {
                                if self.element_stack[i - 1].depth <= target_depth {
                                    break;
                                }
                                i -= 1;
                            }

                            let mut popped = Vec::new();
                            for _ in i..length {
                                popped.push(self.element_stack.pop().unwrap().element);
                            }
                            // reverse to restore original front-back order if push_front was used
                            popped.reverse();
                            current.children = popped;

                            let se = StackElement {
                                element: current,
                                depth: self.depth,
                            };
                            self.element_stack.push(se);
                        }
                    }
                    ParseState::State8 => {}
                    _ => {}
                }
            }

            if next_state == ParseState::StateError {
                panic!("error while parsing");
            }
            self.state = next_state;
        }

        self.element_stack.pop().map(|se| se.element)
    }
}

pub fn parse_xml(text: &str) -> Option<XMLElement> {
    let mut parser = XMLParser::new(text);
    parser.parse()
}
