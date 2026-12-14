<!-- /welcome: finishing an account. Reads the profile, asks the engine about the username as it is typed (a moment after the last key), saves, then opens the dashboard. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { ApiError, call } from "../../../api/call.ts";
  import { identityProfileGet, identityProfileSet, identityUsernameCheck, type UsernameAnswer } from "../../../api/generated/identity.ts";
  import WelcomeView from "./WelcomeView.svelte";
  import { content } from "./content.ts";
  import { kept, type ProfileChoice, type WelcomeState } from "./state.ts";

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
    saving = true;
    saveError = undefined;
    try {
      await call(identityProfileSet, { username: choice.username, name: choice.name, email: choice.email || null });
      // eslint-disable-next-line svelte/no-navigation-without-resolve -- the person's own dashboard
      await goto(content.paths.home);
    } catch (error) {
      saveError = asApiError(error);
    } finally {
      saving = false;
    }
  }
</script>

<WelcomeView {view} {check} {saving} {saveError} onusername={username} onsave={save} />
