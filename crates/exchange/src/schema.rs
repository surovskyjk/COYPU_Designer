//! The JSON Schemas of the documents, as text.

/// Schema of the input document.
pub const INPUT: &str = include_str!("../../../schemas/coypu-designer-input-1.schema.json");
/// Schema of the result document.
pub const RESULT: &str = include_str!("../../../schemas/coypu-designer-result-1.schema.json");
/// Schema of the program's own file, `.coypud`.
pub const CALCULATION: &str = include_str!("../../../schemas/coypu-designer-calculation-1.schema.json");
