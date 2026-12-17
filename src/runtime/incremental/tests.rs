mod fixtures;
mod lifecycle;
mod limits;
mod localized;
mod mode;
mod ordering;
mod orders;
mod propagation;
mod support;

use serde_json::json;

use super::{Index, State};
use crate::compiler;
use crate::limits::Limits;
use crate::model::Fact;
use crate::runtime::test_support::{FactChange, ScanOracle};

use fixtures::*;
