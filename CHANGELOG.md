# Changelog

## Unreleased

### Added
- Working classic-BASIC interpreter replacing the template stub: line lexer
  (`src/lexer.rs`), recursive-descent parser (`src/parser.rs`), and flat-pc
  evaluator (`src/eval.rs`) supporting REM/LET/PRINT/INPUT/IF-THEN-ELSE/
  FOR-NEXT/WHILE-WEND/GOTO/GOSUB-RETURN/END, arithmetic `+-*/^`, comparisons,
  AND/OR/NOT, and ABS/INT/SQR/LEN functions.
- `sigmaos-basic` CLI: run `.bas` files or stdin (`-`), `--input` flags for
  non-interactive INPUT.
- 23 AAA tests; clippy `-D warnings` and rustfmt clean.

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS SigmaOS-basic component
