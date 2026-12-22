+++
kind = "how_to"
title = "Connect Claude to {product}"
description = "Add {product} to Claude as a custom connector, sign in, and approve it: four steps, about two minutes."
author = "{operator}"
tags = ["claude", "setup"]
status = "published"
published = 2026-12-21
category = "Getting started"
minutes = 2
share_image = "preview.png"

[[steps]]
title = "Open Claude's connectors"
text = "In Claude (on the web, the desktop app or your phone): **Customize**, then **Connectors**, then **Add**, then *Add custom connector*."

[[steps]]
title = "Name it and give its address"
text = "Name it {product}, and use the MCP address on [the docs page](/docs). Leave the OAuth fields empty: Claude registers itself."

[[steps]]
title = "Sign in"
text = "Choose **Connect**. Claude opens {product}'s sign-in: sign in with your passkey, or the way your hub's operator set up."

[[steps]]
title = "Approve it"
text = "Approve Claude on the page that follows. You see every AI app you connected, and end any of them, from your account."
+++
Claude reaches your machines through {product} once it is connected as a custom connector. Any
other AI app that takes a remote MCP server with OAuth connects the same way, at the same
address.
