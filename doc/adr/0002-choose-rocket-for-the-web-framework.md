# 2. Choose Rocket for the web framework

Date: 2026-12-26

## Status

Accepted

## Context

We need to choose a web framework for the API server.
The framework should balance ease of use with the performance guarantees of Rust,
while providing enough maturity and active maintenance to support continued development.
Rocket is being considered because it offers an ergonomic routing API,
built-in support for common web application concerns, and sensible defaults.

## Decision

The project will use Rocket as the web framework for the API server.
Rocket will provide HTTP routing, request handling and JSON serialization.

## Consequences

Rocket provides a small, expressive API for defining routes and handlers,
which should reduce boilerplate and make the API easier to implement and maintain.
Using Rust with Rocket also preserves type safety and the framework's built-in conventions should help keep new endpoints consistent.

The application becomes dependent on Rocket's APIs and release cycle, so framework upgrades may require source changes.
This risk will be mitigated by isolating framework-specific code, keeping dependencies pinned and reviewed,
and covering routes and request handling with focused tests.
