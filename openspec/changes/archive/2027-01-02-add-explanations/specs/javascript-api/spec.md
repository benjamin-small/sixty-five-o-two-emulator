# Spec Delta

## ADDED Requirements

### Requirement: Facts in JavaScript
JavaScript SHALL be able to read the entries, find them in all the ways that Rust can, and measure an instruction. The text SHALL be a file apart from the WebAssembly, so that a page can fetch it when it likes.

#### Scenario: A page of someone else
- **WHEN** a script hands the text to the library and asks for `flag/z`
- **THEN** it gets the name, the paragraphs and the links as plain values
