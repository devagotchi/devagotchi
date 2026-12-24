---
status: accepted
categories: [identity]
decides: A person signs in with a passkey, and a password is never asked for.
date: 2026-12-24
---

# ADR 0035: A person signs in with a passkey, and a password is never asked for

## Context and problem statement

Sign-in asks for a password today.

## Decision drivers

- A password is phished.

## Decision

1. Sign-in takes a passkey.

### What it replaces

The password form.

## Considered options

- Keep the password: phished. Not taken.

## Consequences

Better: nothing to phish.

## Confirmation

| Rule | State | Holds |
|---|---|---|
| `identity.passkey-only` | new | point 1 |

## The work it creates

- Remove the password form.

## Accepted with

Its owner's own words, quoted with their date.

## Sources

- A page, with the date it was read.

## Amendment 2026-12-30: a recovery code

A recovery code is kept beside the passkey.
