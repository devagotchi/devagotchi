+++
title = "How do I add a machine?"
description = "Ask your AI to add one, or add it from your account: one line on the machine, and it is online."
author = "{operator}"
tags = ["machines", "setup"]
status = "published"
published = 2026-12-21
category = "Getting started"
+++
Ask your AI to add one: a server, a PC or a laptop. It hands you one setup link that needs no
sign-in: press one button, paste one line on that machine, and your AI follows each step until
the machine is online. Signed in, you can also add one from your account page.

## What the line does

It installs {product} for the user who runs it, gives the machine its own key, and starts the
machine's broker and its link, now and whenever the computer starts. Nothing on the machine
listens on the network: the link dials out to the hub.

## Which systems

- Linux and macOS: one line, on x86_64 and ARM64, with no `sudo`.
- Windows: one line in PowerShell, with no administrator.
- Docker Compose, and a server that runs {product} as its own account from boot.

Every system and what it needs is on the [docs](/docs) page.
