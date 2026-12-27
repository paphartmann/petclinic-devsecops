# 2. Choose Rocket for the web framework

Date: 2026-12-26

## Status

Accepted

## Context

We need to choose a web framework for the API server.
The main criteria are mature, actively maintained libraries.

## Decision

The project will use Rocket as the web framework for the API server.
Rocket is selected because it is a mature, actively maintained Rust library
that has a sufficiently stable API and ecosystem support for continued development.
This is also due to its simple API, routing macros, and integration with Rust's
type system and performance characteristics.

## Consequences

Rocket provides a small, expressive API for defining routes and handlers,
which should reduce boilerplate and make the API easier to implement and maintain.
Using Rust with Rocket also preserves type safety and the framework's built-in conventions should help keep new endpoints consistent.

The application becomes dependent on Rocket's APIs and release cycle, so framework upgrades may require source changes.
This risk will be mitigated by isolating framework-specific code, keeping dependencies pinned and reviewed,
and covering routes and request handling with focused tests.
