//! Generated message titles (DESIGN §6.1): an i18n key and typed values,
//! formatted by the interface in the user's language.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub enum HeadlineParam {
    /// Cents, shown abbreviated in the display unit.
    Money {
        name: String,
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        cents: i64,
    },
    /// Basis points, shown as a percentage.
    Bps {
        name: String,
        value: i32,
    },
    /// A management family, a balance or a system line.
    Line {
        name: String,
        code: String,
    },
    Account {
        name: String,
        code: String,
    },
    Entity {
        name: String,
        code: String,
    },
    Version {
        name: String,
        code: String,
    },
    Bu {
        name: String,
        code: String,
    },
    /// A whole number (count of lines, of cells…).
    Count {
        name: String,
        #[cfg_attr(feature = "ts", ts(type = "number"))]
        value: i64,
    },
    /// A label entered by the user (value of a transverse axis…), shown as is.
    Text {
        name: String,
        value: String,
    },
    /// An indicator of the KPI catalog (EX-D07).
    Kpi {
        name: String,
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct Headline {
    pub key: String,
    pub params: Vec<HeadlineParam>,
}

impl Headline {
    pub(crate) fn new(key: &str) -> Self {
        Self {
            key: key.to_owned(),
            params: Vec::new(),
        }
    }

    pub(crate) fn money(mut self, name: &str, cents: i64) -> Self {
        self.params.push(HeadlineParam::Money {
            name: name.to_owned(),
            cents,
        });
        self
    }

    pub(crate) fn bps(mut self, name: &str, value: i32) -> Self {
        self.params.push(HeadlineParam::Bps {
            name: name.to_owned(),
            value,
        });
        self
    }

    pub(crate) fn line(mut self, name: &str, code: &str) -> Self {
        self.params.push(HeadlineParam::Line {
            name: name.to_owned(),
            code: code.to_owned(),
        });
        self
    }

    pub(crate) fn entity(mut self, name: &str, code: &str) -> Self {
        self.params.push(HeadlineParam::Entity {
            name: name.to_owned(),
            code: code.to_owned(),
        });
        self
    }

    pub(crate) fn bu(mut self, name: &str, code: &str) -> Self {
        self.params.push(HeadlineParam::Bu {
            name: name.to_owned(),
            code: code.to_owned(),
        });
        self
    }

    pub(crate) fn count(mut self, name: &str, value: i64) -> Self {
        self.params.push(HeadlineParam::Count {
            name: name.to_owned(),
            value,
        });
        self
    }

    pub(crate) fn text(mut self, name: &str, value: &str) -> Self {
        self.params.push(HeadlineParam::Text {
            name: name.to_owned(),
            value: value.to_owned(),
        });
        self
    }

    pub(crate) fn account(mut self, name: &str, code: &str) -> Self {
        self.params.push(HeadlineParam::Account {
            name: name.to_owned(),
            code: code.to_owned(),
        });
        self
    }

    pub(crate) fn kpi(mut self, name: &str, code: &str) -> Self {
        self.params.push(HeadlineParam::Kpi {
            name: name.to_owned(),
            code: code.to_owned(),
        });
        self
    }

    pub(crate) fn version(mut self, name: &str, code: &str) -> Self {
        self.params.push(HeadlineParam::Version {
            name: name.to_owned(),
            code: code.to_owned(),
        });
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_typed_parameters_in_order() {
        let m = Headline::new("k").money("a", 5).bps("b", -12).entity("c", "UA");
        assert_eq!(m.key, "k");
        assert_eq!(m.params.len(), 3);
        assert_eq!(
            m.params[1],
            HeadlineParam::Bps {
                name: "b".into(),
                value: -12
            }
        );
    }
}
