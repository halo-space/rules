mod cardinality;
mod fixtures;
mod lifecycle;
mod limits;
mod localized;
mod ordering;
mod propagation;
mod support;

use serde_json::json;

use super::{Network, State};
use crate::compiler;
use crate::limits::Limits;
use crate::model::Fact;
use crate::runtime::test_support::{FactChange, ScanOracle};

use fixtures::*;
