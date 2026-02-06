# Interpreter

This repository contains language lexer, parser, virtual machine and interpreter for Robert Nystrom's `lox` language from the [Crafting Interpreters](https://craftinginterpreters.com/contents.html) book.

## Goals

This is to show case modern Rust, using a few excellent libraries. It's a good opportunity to get experience with the following crates.

* [`ariadne`] - a compiler diagnostics crate for error reporting
* [`chumsky`] - a parser library & parser combinator
* [`logos`] - a fast / simple lexer
* [`rowan`] - generic library for syntax trees (maybe useful?)


<!-- External references -->

[`ariadne`]: https://github.com/zesterer/ariadne
[`chumsky`]: https://github.com/zesterer/chumsky/
[`logos`]: https://github.com/maciejhirsz/logos
[`rowan`]: https://github.com/rust-analyzer/rowan
