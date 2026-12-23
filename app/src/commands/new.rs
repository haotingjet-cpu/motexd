use crate::ops;
use std::error::Error;

pub fn exec(ops: &ops::NewOptions) -> Result<(), Box<dyn Error>> {
    ops::new(ops)
}
