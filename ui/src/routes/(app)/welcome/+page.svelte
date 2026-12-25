<!-- /welcome: finishing an account. Reads the profile, asks the engine about the username as it is typed (a moment after the last key), saves, then goes to the hub's root, which opens each person's own place (Cloud Admin for the operator, Home for a customer). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { identityProfileGet, identityProfileSet, identityUsernameCheck, type UsernameAnswer } from "../../../api/generated/identity.ts";
  import WelcomeView from "./WelcomeView.svelte";
  import { content } from "./content.ts";
  import { kept, profileOf, type ProfileChoice, type WelcomeState } from "./state.ts";

  let view = $state<WelcomeState>({ kind: "loading" });
  let check = $state<UsernameAnswer | undefined>();
  let saving = $state(false);
  let saveError = $state<ApiError | undefined>();
  let timer: ReturnType<typeof setTimeout> | undefined;

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  onMount(() => {
    call(identityProfileGet, undefined)
      .then((profile) => (view = { kind: "shown", profile }))
      .catch((error) => (view = { kind: "refused", error: asApiError(error) }));
    return () => clearTimeout(timer);
  });

  function username(typed: string) {
    clearTimeout(timer);
    if (!kept(typed)) return;
    timer = setTimeout(() => {
      call(identityUsernameCheck, { name: typed })
        .then((answer) => (check = answer))
        .catch(() => (check = undefined));
    }, 300);
  }

  async function save(choice: ProfileChoice) {
    if (view.kind !== "shown") return;
    saving = true;
    saveError = undefined;
    try {
      await call(identityProfileSet, profileOf(view.profile, choice));
      window.location.assign(content.paths.next);
    } catch (error) {
      saveError = asApiError(error);
    } finally {
      saving = false;
    }
  }
</script>

<WelcomeView {view} {check} {saving} {saveError} onusername={username} onsave={save} />
