# Interpreter

This repository contains language lexer, parser, virtual machine and interpreter for Robert Nystrom's `lox` language from the [Crafting Interpreters](https://craftinginterpreters.com/contents.html) book.

## Goals

This is to show case modern Rust, using a few selected libraries. It's a good opportunity to get experience with the following crates.

* [`logos`] - a fast / simple lexer
* [`chumsky`] - a parser library & parser combinator
* [`ariadne`] - a compiler diagnostics crate for error reporting

The idea is not to translate the content to code directly, but to learn how to use the existing libraries to provide the same functionality.


<!-- External references -->

[`ariadne`]: https://github.com/zesterer/ariadne
[`chumsky`]: https://github.com/zesterer/chumsky/
[`logos`]: https://github.com/maciejhirsz/logos
