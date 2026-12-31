# 2. Choose Rocket for the web framework

Date: 2026-12-26

## Status

Accepted

## Context

A web framework needs to be chosen for the API server.
The main criteria are mature, actively maintained libraries.

## Decision

The project will use Rocket as the web framework for the API server.
Rocket is selected because it is a mature, actively maintained Rust library
that has a sufficiently stable API and ecosystem support for continued development.
This is also due to its simple API, routing macros, and integration with Rust's type system.

## Consequences

Rocket provides a small, expressive API for defining routes and handlers,
which should reduce boilerplate and make the API easier to maintain.
Benchmarks show that Rocket is a little bit slower than other web frameworks, such as axum and actix.
