// Passkeys on the hub's own pages: make one from an owner link, by claiming a new hub, or to
// secure the account this browser is signed in to; sign in with one; or approve a root step.
// The hub checks everything; this only moves bytes between the browser's WebAuthn API and
// the hub, base64url on the wire. No other script runs on these pages.
"use strict";

(function () {
  const b64 = {
    decode(text) {
      const plain = text.replace(/-/g, "+").replace(/_/g, "/");
      const padded = plain + "=".repeat((4 - (plain.length % 4)) % 4);
      return Uint8Array.from(atob(padded), (c) => c.charCodeAt(0)).buffer;
    },
    encode(buffer) {
      const bytes = new Uint8Array(buffer);
      let text = "";
      for (const byte of bytes) text += String.fromCharCode(byte);
      return btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
    },
  };

  async function post(path, body) {
    const response = await fetch(path, {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body || {}),
    });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) {
      throw new Error(answer.message || "The hub did not accept that. Try again.");
    }
    return answer;
  }

  function say(text) {
    const status = document.getElementById("passkey-status");
    if (status) status.textContent = text;
  }

  function supported() {
    if (!window.PublicKeyCredential || !navigator.credentials) {
      say("This browser cannot use passkeys. Open this page in a current browser.");
      return false;
    }
    return true;
  }

  // The owner's link carries its token after "#": read it once, then take it out of the
  // address bar and the history, so it is not left behind on this device.
  // A new link opened in the same tab changes only the hash, so it is taken up then too.
  let link = "";
  function takeLink() {
    if (location.hash.length > 1) {
      link = location.hash.slice(1);
      history.replaceState(null, "", location.pathname);
    }
  }
  if (document.getElementById("passkey-register")) {
    takeLink();
    window.addEventListener("hashchange", takeLink);
  }
  const ownerPasswordLink = document.getElementById("owner-password-link");
  if (ownerPasswordLink) {
    ownerPasswordLink.addEventListener("click", (event) => {
      if (!link) return;
      event.preventDefault();
      location.assign(ownerPasswordLink.href + "#" + encodeURIComponent(link));
    });
  }

  async function register() {
    if (!link) {
      throw new Error("Open the link devagotchi hub owner printed; this page needs it.");
    }
    await makePasskey(await post("/passkey/register/options", { link }));
  }

  // The claim page: the code from the link the hub's log printed (after "#", so it never
  // reached a request line), or typed in. Each press claims again, so a cancelled prompt
  // or an expired link is retried with the same code; the hub answers with the passkey's
  // options and the owner link they are for.
  // A claim link opened in a tab already on this page changes only the hash, so it is
  // taken up then too.
  const claimCode = document.getElementById("claim-code");
  function takeCode() {
    if (location.hash.length > 1) {
      const carried = location.hash.slice(1);
      try {
        claimCode.value = decodeURIComponent(carried);
      } catch (_) {
        claimCode.value = carried;
      }
      history.replaceState(null, "", location.pathname);
    }
  }
  if (claimCode) {
    takeCode();
    window.addEventListener("hashchange", takeCode);
  }

  // The account page of an account nobody secured yet (or a workflow's page): its first
  // passkey, on the authority of this browser's session (no link), then back to the page
  // the button names. A workflow's page first asks its own `data-prepare` address for that
  // session: the browser that did a step there keeps the account (web/workflow.rs).
  let returnTo = null;
  async function add(button) {
    link = "";
    returnTo = button.dataset.returnTo || null;
    if (button.dataset.prepare) {
      const kept = await fetch(button.dataset.prepare, {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/x-www-form-urlencoded" },
        body: "how=passkey",
        redirect: "manual",
      });
      if (kept.status !== 204) {
        throw new Error("This page can no longer keep the account. Ask your AI for a new link.");
      }
    }
    await makePasskey(await post("/passkey/register/options", {}));
  }

  async function claim() {
    const code = claimCode.value.trim();
    if (!code) {
      claimCode.focus();
      throw new Error("Enter the claim code from the hub's log.");
    }
    const name = document.getElementById("claim-name").value.trim();
    const { link: claimed, ...options } = await post("/claim", { code, name: name || null });
    link = claimed;
    await makePasskey(options);
  }

  // The built-in account's recovery codes, shown this once: the page goes on only once the
  // person says they have saved them (identity/accounts/recovery).
  function showRecoveryCodes(codes) {
    return new Promise((resolve) => {
      const form = document.getElementById("claim-form");
      const section = document.createElement("section");
      section.id = "recovery-codes";
      const heading = document.createElement("h2");
      heading.textContent = "Save the built-in account's recovery codes";
      heading.tabIndex = -1;
      const about = document.createElement("p");
      about.textContent =
        "Each code signs the built-in account in once, at this server's own address, if its password is lost. " +
        "They are shown only now: download them or copy them somewhere safe, away from this server.";
      const list = document.createElement("ol");
      for (const code of codes) {
        const item = document.createElement("li");
        const text = document.createElement("code");
        text.textContent = code;
        item.append(text);
        list.append(item);
      }
      const file =
        "Built-in account (admin): recovery codes\n" +
        "Server: " + location.origin + "\n" +
        "Made: " + new Date().toISOString() + "\n" +
        "Each code works once. Keep this file away from the server.\n\n" +
        codes.join("\n") + "\n";
      const actions = document.createElement("p");
      actions.className = "actions";
      const download = document.createElement("a");
      download.className = "button";
      download.id = "recovery-download";
      download.textContent = "Download";
      download.download = "recovery-codes-" + location.hostname + ".txt";
      download.href = URL.createObjectURL(new Blob([file], { type: "text/plain" }));
      const copy = document.createElement("button");
      copy.className = "button";
      copy.type = "button";
      copy.textContent = "Copy";
      copy.addEventListener("click", async () => {
        try {
          await navigator.clipboard.writeText(codes.join("\n"));
          say("Copied.");
        } catch (error) {
          say("Copying is not allowed here; download them instead.");
        }
      });
      actions.append(download, copy);
      const saved = document.createElement("label");
      const check = document.createElement("input");
      check.type = "checkbox";
      check.id = "recovery-saved";
      saved.append(check, " I have saved them somewhere safe");
      const go = document.createElement("button");
      go.className = "button primary";
      go.type = "button";
      go.id = "recovery-continue";
      go.textContent = "Continue to your own account";
      go.disabled = true;
      check.addEventListener("change", () => {
        go.disabled = !check.checked;
      });
      go.addEventListener("click", () => resolve());
      const next = document.createElement("p");
      next.className = "actions";
      next.append(go);
      section.append(heading, about, list, actions, saved, next);
      form.hidden = true;
      form.after(section);
      heading.focus();
    });
  }

  const claimPasswordButton = document.getElementById("claim-password");
  if (claimPasswordButton) {
    claimPasswordButton.disabled = false;
    claimPasswordButton.addEventListener("click", async () => {
      claimPasswordButton.disabled = true;
      try {
        const code = claimCode.value.trim();
        if (!code) {
          claimCode.focus();
          throw new Error("Enter the claim code from the hub's log.");
        }
        const name = document.getElementById("claim-name").value.trim();
        const body = { code, name: name || null };
        // A hosted hub's claim sets the built-in account's password first.
        const builtin = document.getElementById("claim-builtin");
        if (builtin) {
          if (!builtin.value) {
            builtin.focus();
            throw new Error("Choose the built-in account's password.");
          }
          body.builtin_password = builtin.value;
        }
        const answer = await post("/claim", body);
        if (Array.isArray(answer.recovery_codes) && answer.recovery_codes.length > 0) {
          await showRecoveryCodes(answer.recovery_codes);
        }
        location.assign("/owner/password#" + encodeURIComponent(answer.link));
      } catch (error) {
        say(error.message);
        claimPasswordButton.disabled = false;
      }
    });
  }

  async function makePasskey(options) {
    say("Making the passkey for " + options.user.displayName + "…");
    const publicKey = Object.assign({}, options, {
      challenge: b64.decode(options.challenge),
      user: Object.assign({}, options.user, { id: b64.decode(options.user.id) }),
      excludeCredentials: options.excludeCredentials.map((c) =>
        Object.assign({}, c, { id: b64.decode(c.id) })
      ),
    });
    const credential = await navigator.credentials.create({ publicKey });
    const response = credential.response;
    const key = response.getPublicKey && response.getPublicKey();
    if (!key) {
      throw new Error("This browser did not hand over the new passkey's key. Update it and try again.");
    }
    const done = await post("/passkey/register", {
      link: link || null,
      id: b64.encode(credential.rawId),
      clientDataJSON: b64.encode(response.clientDataJSON),
      authenticatorData: b64.encode(response.getAuthenticatorData()),
      publicKey: b64.encode(key),
      publicKeyAlgorithm: response.getPublicKeyAlgorithm(),
      returnTo: returnTo,
    });
    location.assign(done.next);
  }

  async function signIn(button) {
    const options = await post("/passkey/sign-in/options");
    const publicKey = Object.assign({}, options, {
      challenge: b64.decode(options.challenge),
    });
    const credential = await navigator.credentials.get({ publicKey });
    const response = credential.response;
    const done = await post("/passkey/sign-in", {
      id: b64.encode(credential.rawId),
      clientDataJSON: b64.encode(response.clientDataJSON),
      authenticatorData: b64.encode(response.authenticatorData),
      signature: b64.encode(response.signature),
      userHandle: response.userHandle ? b64.encode(response.userHandle) : null,
      returnTo: button.dataset.returnTo || "/account",
    });
    location.assign(done.next);
  }

  // A root step's page (machines/root_steps): a passkey assertion made for this one step
  // approves it. The button names where its options and its answer go.
  async function confirm(button) {
    const options = await post(button.dataset.options);
    const publicKey = Object.assign({}, options, {
      challenge: b64.decode(options.challenge),
      allowCredentials: options.allowCredentials.map((c) =>
        Object.assign({}, c, { id: b64.decode(c.id) })
      ),
    });
    const credential = await navigator.credentials.get({ publicKey });
    const response = credential.response;
    const done = await post(button.dataset.confirm, {
      challenge: options.challenge,
      id: b64.encode(credential.rawId),
      clientDataJSON: b64.encode(response.clientDataJSON),
      authenticatorData: b64.encode(response.authenticatorData),
      signature: b64.encode(response.signature),
    });
    location.assign(done.next);
  }

  function wire(id, run) {
    const button = document.getElementById(id);
    if (!button) return;
    button.disabled = false;
    button.addEventListener("click", async () => {
      if (!supported()) return;
      button.disabled = true;
      say("Waiting for your passkey…");
      try {
        await run(button);
      } catch (error) {
        // Cancelling the browser's prompt is not an error worth a red line.
        say(error && error.name === "NotAllowedError"
          ? "Cancelled. Press the button to try again."
          : (error && error.message) || "That did not work. Try again.");
        button.disabled = false;
      }
    });
  }

  // The email link's page: the token after "#" goes into the form, and out of the address
  // bar and the history.
  const emailToken = document.getElementById("email-token");
  if (emailToken && location.hash.length > 1) {
    emailToken.value = location.hash.slice(1);
    history.replaceState(null, "", location.pathname + location.search);
  }

  wire("passkey-register", register);
  wire("passkey-sign-in", signIn);
  wire("passkey-claim", claim);
  wire("passkey-add", add);
  wire("passkey-confirm", confirm);

  // The claim form submits with Enter too, and never as a plain form post.
  const claimForm = document.getElementById("claim-form");
  if (claimForm) {
    claimForm.addEventListener("submit", (event) => event.preventDefault());
  }
})();
