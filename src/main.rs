mod article;
mod highlight;
mod site;

use std::error::Error;
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    site::build(Path::new("dist"))
}
