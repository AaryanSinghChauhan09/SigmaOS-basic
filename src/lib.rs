//! SigmaOS-basic — a small classic-BASIC interpreter.
//!
//! Line-oriented language in the spirit of Dartmouth BASIC:
//!
//! ```text
//! 10 LET X = 1 + 2 * 3
//! 20 PRINT "X =", X
//! 30 FOR I = 1 TO 5
//! 40   PRINT I
//! 50 NEXT I
//! 60 END
//! ```
//!
//! Supported statements: `REM`, `LET`, `PRINT`, `INPUT`, `IF .. THEN .. [ELSE ..]`,
//! `FOR .. TO .. [STEP ..]` / `NEXT`, `WHILE` / `WEND`, `GOTO`, `GOSUB` / `RETURN`,
//! `END`. Expressions support numbers, strings, variables, `+ - * / ^`,
//! parentheses, comparisons (`= <> < <= > >=`), `AND`/`OR`/`NOT`, and the
//! functions `ABS`, `INT`, `SQR`, `LEN`. Line numbers enable `GOTO`/`GOSUB`.
//!
//! The interpreter is deterministic and side-effect-light: output is
//! collected into a caller-provided buffer, input comes from a slice of
//! strings, so tests and embedders fully control I/O.

#![forbid(unsafe_code)]

pub mod eval;
pub mod lexer;
pub mod parser;

pub use eval::{BasicError, Program, Value};
pub use parser::Stmt;
