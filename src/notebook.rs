//! What a notebook contains, and how it is written as an '.ipynb' file.

use serde_json::{Value, json};

pub struct NbCell {
    pub source: String,
    pub output: String,
}

pub fn to_ipynb(cells: &[NbCell]) -> String {
    let cells: Vec<Value> = cells.iter().map(cell_to_json).collect();
    let notebook = json!({
        "cells": cells,
        "metadata": { "language_info": {"name": "python"}},
        "nbformat": 4,
        "nbformat_minor": 4,
    });
    format!("{notebook:#}\n")
}

fn cell_to_json(cell: &NbCell) -> Value {
    let outputs = if cell.output.is_empty() {
        json!([])
    } else {
        json!([{ "output_type": "stream", "name": "stdout", "text": cell.output}])
    };
    json!({
        "cell_type": "code",
        "execution_count": null,
        "metadata": {},
        "outputs": outputs,
        "source": cell.source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_code_and_output_of_each_cell() {
        let cells = [
            NbCell {
                source: "x = 5".to_string(),
                output: String::new(),
            },
            NbCell {
                source: "print(x)".to_string(),
                output: "5\n".to_string(),
            },
        ];

        let text = to_ipynb(&cells);
        let notebook: Value = serde_json::from_str(&text).unwrap();

        assert_eq!(notebook["nbformat"], 4);
        assert_eq!(notebook["cells"][0]["source"], "x = 5");
        assert_eq!(notebook["cells"][0]["outputs"], json!([]));
        assert_eq!(notebook["cells"][1]["source"], "print(x)");
        assert_eq!(notebook["cells"][1]["outputs"][0]["text"], "5\n");
    }
}
