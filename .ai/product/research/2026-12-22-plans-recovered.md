---
status: active
area: product
kind: research
updated: 2026-12-22
---

# Plans recovered, 2026-12-22: every plan the operator stated, and where each lives now

- Request: the operator, 2026-12-22: "we offer paid premium self-branding or premium users get to
  pick their own .devagotchi.com and eventually .shippin.to eventually this was all discussed and
  needs to be properly organized and interwoven for ensuring my plans are being recovered and
  captured".
- What this is: every distinct plan statement found, with the home that holds it now. Each
  statement is in the operator's words, dated, and each home is a plan, decision or reference that
  already owned the topic (ADR 0025 point 1). No second plan was started. Statements that changed a
  milestone are in [the playback](../plans/vision-playback.md) as proposed items `rec-a` to `rec-g`; POA&M
  numbers are given when they are merged.
- Read from: `main` at `d31541cc`, the commit in which the operator accepted ADRs 0012 to 0019 and
  0021 to 0025, then rebased onto `09b6fc96` (ADR 0027, proposed).

## What was missing or stale, and where each lives now

1. **The second suffix was wrong.** Cloud-edition decision 3 named `hub.shippin.app`, which an
   agent had proposed and the operator had called out.
   - Corrected to his words: `.devagotchi.com` now, `shippin.to` later.
   - The recommended shape is beside it, for him to choose: `<name>.hub.devagotchi.com`, then
     `<name>.shippin.to`, each on the Public Suffix List.
   - [cloud-edition](../../commercial/plans/cloud-edition.md) decision 3; docs/platform.md, "The addresses".
2. **Premium tiers were not his words anywhere.** These are self-branding and a name the customer
   picks. They now map to the Starter and Brand tiers, held as plan entitlements (ADR 0027,
   proposed, on main since 09b6fc96, whose tier table agrees). Cloud-edition decision 6; playback M6, `rec-a`.
3. **`shippin.to` was in no file.** It is now in cloud-edition decision 3 and in "The suite
   around the service".
4. **The suite around the hosted service** had no home. That covers lazy provisioning, the
   shippin.ai devspace and its community, Shippin's free tiers as starters, and fuqn. It now has
   one: cloud-edition, "The suite around the service".
5. **The three markets** (indie and solo, small and medium business, enterprise) are now in
   [editions](../plans/editions.md), "Who each is for".
6. **AgenticFF's basic flow in the self-hosted release** is now in editions, with the choice of
   what stays out left to the operator.
7. **Porta, the AI gateway, with Bifrost in its place today,** was one line in the playback. It is
   now [connections](../../connections/plans/connections-gateway.md) X11, linked from the
   [chat space](../plans/chat-space.md). Playback `rec-d`.
8. **Vaultix's free tier, offered from Devagotchi,** is now connections X12. Playback `rec-e`.
9. **The plugin's local copy was stale.** [Plugins](../../clients/plans/plugins.md) G12 said the
   plugin keeps no state; the operator said SQLite on 2026-12-19. Corrected, with his open question
   of 2026-12-21.
10. **Two kinds of plugin** (for AI clients, and for Devagotchi itself) are now in the plugins plan's
    decisions.
11. **Android first, the iPhone later,** is now in [mobile](../../ui/plans/mobile-experience.md), "Which
    phone first", and in docs/product.md, "Where it runs". Playback `rec-b`. POA&M 14 and 82 still
    ask for both phones at once; the POA&M is not edited here.
12. **Linking a sign-in method later, and Nomen's sign-in address,** are now in
    [identity](../../identity/plans/identity.md).
13. **Three items had no live plan:** DataMaestro, the benchmark harness and its social visuals,
    and the landing page's interactive series. They are now [commercial-launch](../plans/commercial-launch.md)
    2.3, 6.3 and 7.1. Playback `rec-f` and `rec-g`.
14. **Cloudflare recommended, with a referral link,** is now
    [platform-foundations](../../ops/plans/platform-foundations.md) D10. Playback `rec-c`.
15. **docs/platform.md's customer-address row said "missing".** Names and own domains are built in
    core, against stand-ins; the row is corrected. Two code comments still give `hub.shippin.app` as
    the example suffix (`engine/hub/src/config/tenancy.rs:8`, `engine/hub/src/tenancy/hosts/mod.rs:2`).
    This commit changes documents only, so they wait for the next commit in that code.
16. **The playback showed ADRs 0012 to 0019 and 0021 to 0025 as proposed.** They were accepted on
    2026-12-22. They are shown accepted, with D4, D8 and D9 decided. Section 1 and the journeys
    now link to each home above.

## For the operator to decide

- **The suffix for chosen names:** `<name>.hub.devagotchi.com` (recommended), or
  `<name>.devagotchi.com` as you said it. Later, `shippin.to` would carry only customers' names, as
  `vercel.app` does. The reasons are in cloud-edition decision 3.
- **One premium tier or two:** a chosen name and self-branding together, or as two steps. Also
  whether a chosen name needs a paid plan at all (cloud-edition decision 6).
- **AgenticFF in the self-hosted release:** which parts of AgenticFF stay out (editions).
- **fuqn:** what it is to Devagotchi. Nothing of it is in this repository.
- **Devagotchi's own plug-ins:** core's extension points opened to others (recommended), or
  something new (plugins, decisions).
- **The plugin's store:** one SQLite copy per machine, with the hub authoritative (recommended,
  ADR 0002), or per-agent stores (plugins G12).
- **The playback's proposed items** `rec-a` to `rec-g`: whether each joins its milestone, and its
  POA&M number. Taking `rec-b` would also mean changing POA&M 14 and 82 to Android first.
- **Two ideas with no home**, kept or dropped:
  - the PDF turned into an image for the AI (R74);
  - your font collection (R115).
- **AgentHub's licence:** AgentHub is BUSL-1.1 and core is FSL-1.1-ALv2 (R23; ADR 0007 finding
  7, parked).

## How it was found

- **The memory of this repository's sessions:** 32 notes, read only and never changed. The ones
  that hold plans: devagotchi-product-vision, devagotchi-application-before-cloud,
  devagotchi-commercial-first-2026-12-07, devagotchi-focus-core-flow, devagotchi-order-after-telemetry,
  devagotchi-agenthub-submodule, devagotchi-roles-and-build-not-audit, devagotchi-ui-requirements,
  liftoffdb, product-insight-pseudonymous-stats, claim-link-may-be-shared,
  claim-only-when-it-serves-others, devagotchi-alpha-means-prerelease and
  devagotchi-absorb-first-big-batches. The rest record how to work, not what to build.
- **The session transcripts of this repository's project folder** (three files, 2026-11-07 to
  2026-12-23 UTC). A script streamed them and kept only what the operator typed: 501 messages, and
  147 more sent while an agent was working, 648 in all. It printed the ones that name a plan, with
  their date and an excerpt. No other project folder is this repository's. Shippin's and Nomen's
  folders belong to other repositories and were not read.
- **The repository:** the product area's plans, the UI area, the operator rules, docs/product.md,
  docs/platform.md, the decisions, the POA&M (read, not edited), and the plans each statement
  pointed to.
- **Dates:** transcript dates are UTC. The operator's evening of 2026-12-22 shows as 2026-12-23 UTC
  and is dated 2026-12-22 here.
- **Left out:**
  - credentials (one message held a test account and its password);
  - personal details;
  - everything said in anger that states no plan.
- **Where an agent's note disagrees with the words, the words hold:**
  - The application-before-cloud note credits the operator with `hub.shippin.app` and a `.cloud`
    domain on 2026-12-06. The product-vision note says `hub.shippin.app` was an agent's proposal
    and was called out on 2026-12-10. His own words for that day are not in the transcripts.
  - "Mission control" (enterprise): on 2026-12-05 he first said "a separate repo", then, the same
    day, answering what that meant: "can just be enterprise as a clear boundary that seems to be
    the common practice and it will stay with devagotchi". The later words hold, as the
    product-vision note has it: an enterprise boundary inside the core repository. The separate
    commercial repository of ADR 0007 is the hosted edition, not mission control.
  - The claim-link note says 24 hours. On 2026-12-22 he said one hour (POA&M 87).

## Every statement found

Status words:
- **captured:** as said, in the home named.
- **corrected here:** its home said something else, and the later words now hold.
- **added here:** no file held it.
- **contradicted by a later statement:** the later one holds, both dated.
- **for the operator to decide.**
- **being captured elsewhere:** another branch's work.

Sources: `memory: <note>`, `transcript <date>` (and "mid-turn" for a message sent while an agent
was working), or `repo: <file>`.

### A. Editions, markets and the suite

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R1 | 2026-11-15 | "We provide github that allows them to host their own as a founder we then also offer managed/consulting deployments and then we have the commercial cloud" | transcript 2026-11-15; memory: devagotchi-product-vision | captured | editions.md "How each edition is claimed and run"; docs/product.md "Editions" |
| R2 | 2026-11-15 | "the commercial cloud is authored so on demand/lazy provisioning so until they take advantage of vaultix, and the others it stays dormant" | transcript 2026-11-15; memory: devagotchi-product-vision | captured | ADR 0006 point 3 (activation provisions an app); cloud-edition C10; gathered in cloud-edition "The suite around the service" |
| R3 | 2026-11-15 | "when we fold it all under the shippin.ai devspace they can activate as part of the community now rroflow/rrflow" | transcript 2026-11-15 | added here | cloud-edition "The suite around the service" |
| R4 | 2026-11-18 | "devagotchi gets built as shippin.to" | transcript 2026-11-18; memory: devagotchi-product-vision | added here | cloud-edition decision 3 and "The suite around the service" |
| R5 | 2026-11-18 | "devagotchi and wardenmesh for the indie/solo the enterprise the small/med business" | transcript 2026-11-18 | added here | editions.md "Who each is for" |
| R6 | 2026-11-18 | "agenthub is onyl separated because 1. it should be 2. so we can pull it into shippin panel" | transcript 2026-11-18 | captured | operator-rules 5; editions.md (AgenticFF provided by Devagotchi or by Shippin); ADR 0005 |
| R7 | 2026-11-29 | "AgentHub does not have to be its own repo but it does need to be its own boundary/crate"; renamed AgenticFF the same day | transcript 2026-11-29; memory: devagotchi-agenthub-submodule | captured; operator-rules 5 still says "its own repo" (playback D10) | program.md §1; commercial-launch 10.4; the `agenticff/` submodule |
| R8 | 2026-12-19 | "agenthub and agenticFF where the same thing" | transcript 2026-12-19 | captured | docs/product.md intent 7; commercial-launch 10.4 |
| R9 | 2026-11-17 to 2026-12-19 | "the agenthub is limited" (11-17); "a basic version not the full" (11-18); "solo/founder release will just have a basic version of the pipeline driven agenticFactoryFlow" (12-05); "full capabilities from desktop commander and agent-hub" (12-09); "a more limited version" (12-19) | transcripts | added here; what stays out is for the operator | editions.md "AgenticFF in the self-hosted release" |
| R10 | 2026-12-05 | "get the missioncontrol planned out properly with clear understanding that we have it as a separate repo" | transcript 2026-12-05 | contradicted by a later statement the same day ("can just be enterprise as a clear boundary ... it will stay with devagotchi") | the enterprise boundary inside the core repository (memory: devagotchi-product-vision); ADR 0007's second repository is the hosted edition |
| R11 | 2026-12-09 | "we have three relesases right? Solo/founder ... the official commercial release, and then ... the internal build" | transcript 2026-12-09 | captured | roadmap.md "The three builds" |
| R12 | 2026-12-19 | "the solo founder is important but the commercially available hosted version is the priority" | repo: docs/product.md | captured | docs/product.md intent 1; the POA&M's head |
| R13 | 2026-12-19 | "the solo/founder and then the commercially hosted enterprise version ... allow those solo founder enthusiast to contact an expert or manage their own instance" | transcript 2026-12-19 | captured | editions.md; POA&M 59 |
| R14 | 2026-12-10 | "every service will run an individual service that can gets wrapped and offered as part of their suite"; "we have app.devagotchi.com shippin is powering devagotchi" | transcript 2026-12-10 (mid-turn); memory: devagotchi-product-vision | captured | ADR 0007 decisions 3 and 4; cloud-edition "The suite around the service" |
| R15 | 2026-12-10 | "we want to be able to have shippin users decide what they use devagotchi, wardenclyffe, but we have it support other thirdparty connectors so the devspace still stays essential" | transcript 2026-12-10 (mid-turn) | captured in part; gathered | connections X9; ADR 0007 decision 3; cloud-edition "The suite around the service" |
| R16 | 2026-12-04 | "shippin services with free tiers as starters once they are all done, social via fuqn and even an AI gateway" | transcript 2026-12-04; memory: devagotchi-product-vision | added here; fuqn for the operator | cloud-edition "The suite around the service"; the gateway is connections X11 |
| R17 | 2026-12-07 | one Shippin ID that Vaultix, Nomen, the Shippin devspace and Wardenclyffe benefit from, "so free tiers have paths to paid"; a connections UI that offers new connections | memory: devagotchi-commercial-first-2026-12-07 | captured | ADR 0006; cloud-edition "The suite around the service" |
| R18 | 2026-11-18 | "I will have the commercial version powered by Shippin.AI and built by wiredFRONT LLC/AngryVibes LLC" | transcript 2026-11-18 | captured | docs/product.md "Editions" 3 |
| R19 | 2026-12-20 | "the commercial/enterprise version that will later be offered as a white label service potentially for enterprise where they order it from us to setup for their infrastructure" | transcript 2026-12-21 UTC | captured | POA&M 90; cloud-edition C11 and decision 6 |
| R20 | 2026-12-19 | "for my commercially hosted yes it will be the official self-branded devagotchi.com" | transcript 2026-12-19 | captured | docs/product.md intent 1 |
| R21 | 2026-12-20 | "we also have it whitelabel for the basics like UI can be changed for a company i.e shippin" | transcript 2026-12-20 (mid-turn) | captured | POA&M 92, 45 |
| R22 | 2026-12-22 | "our clients that get custom deployments, and managed VMs on our servers or else where so we can have clear tags" | transcript 2026-12-22 | captured (the tags proposed) | playback D11; POA&M 60 |
| R23 | 2026-11-11, 11-16, 11-18 | "we will have it be BSL 6 years agpl" (11-11); "the main version truly built FSL License" (11-16); "We will keep it FSL/BSL" (11-18) | transcripts | contradicted by a later statement: FSL holds; AgentHub's BUSL-1.1 is for the operator | LICENSE (FSL-1.1-ALv2); editions.md rule 4; ADR 0007 finding 7 |

### B. The hosted service: tiers, names, billing

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R24 | 2026-11-15, 11-16 | "firecracker/microvms ... to truly offer this for scale including free tier"; "free start on an optimized firecracker vm and then evolve on paid tiers, the commercial will have postgres/clickhouse" | transcripts | captured | cloud-edition C10; ADR 0001 |
| R25 | 2026-11-15 | "If I should not do shared hosting but per instances we can discuss" | transcript 2026-11-15 | captured | ADR 0003, amended 2026-12-06 |
| R26 | 2026-12-07 to 12-19 | "as a paying user is increasing their tiers ... a true dedicated instance" (12-07); "behind the scenes move them to their own instance if paying" (12-08); "by the time i need to move them ... their payment tier will align" (12-19) | transcripts | captured | cloud-edition decision 2; docs/product.md intent 4; POA&M 63, 67 |
| R27 | 2026-12-08 | "let friends and family have "free" where we track the costs and actual usage"; "a tier that works like paid but ... internal views" | transcript 2026-12-08 | captured | cloud-edition C18; roadmap "Hosting" |
| R28 | 2026-12-11 | "billing should be smart and properly have UI that allows me to connect like any commercial app does now ... paypal, stripe" | transcript 2026-12-11 | captured | commercial-launch 4.3; hub-tenancy billing.md |
| R29 | 2026-12-17, 12-20 | "the foundation for subscriptions/one off purchases (one time credits kind of thing)"; "subscriptions and then one off purchases and tiers" | transcripts | captured | commercial-launch 4.6; POA&M 41 |
| R30 | 2026-12-21 | "handle what plans are available and offer specials" | transcript 2026-12-21 | captured | POA&M 98 |
| R31 | 2026-12-22 | "we can easily adjust and move them to true subscriptions later but allow custom early adopter offers/plans" | transcript 2026-12-22 | captured | POA&M 98 |
| R32 | 2026-12-20 | "configurations that only apply to their own hub/space and then the specific configurations ... shared with specific tiers that have those feature flags" | transcript 2026-12-21 UTC | captured | POA&M 88 |
| R33 | 2026-12-06 | free users on a friendly random name; paid on `username.hub.devagotchi.com`, `.hub.shippin.app` or a `.cloud` domain, or their own domain by CNAME with a UI that adds the record; email a separate identity; a moderated display name | memory: devagotchi-application-before-cloud (an agent's record; the words are not in the transcripts read) | corrected here: `hub.shippin.app` was an agent's proposal (memory: devagotchi-product-vision), `.cloud` is not in the 2026-12-22 list | cloud-edition decisions 3 and 5; C12, C13, C15 |
| R34 | 2026-12-22 | "we offer paid premium self-branding or premium users get to pick their own .devagotchi.com and eventually .shippin.to" | transcript 2026-12-23 UTC (mid-turn); memory: devagotchi-application-before-cloud | corrected here; the suffix and the tiers are for the operator | cloud-edition decisions 3 and 6; docs/platform.md "The addresses"; playback 2.3 step 12 and `rec-a` |
| R35 | 2026-11-18 | the plugin "would dynamically show their isntance whether its self-hosted on their own domain or cloud or vm with a provided subdomain url or it could be the one we are providing free/paid tiers" | transcript 2026-11-18 | captured | plugins G15 |
| R36 | 2026-12-19, 12-21 | "properly variable ... mcp.domain.** or domain.**/mcp"; "when the user sets their own domain for their solo/founder version their sparedomain.com becomes devagotchi" | transcripts | captured | ADR 0011 |
| R37 | 2026-12-16, 12-19 | "the product is devagotchi.com, auth.devagotchi.com, mcp.devagotchi.com" (as commercial-launch.md quotes it); "ops/managment cloud panel and then if I am a customer I am able to access my hosted hub space" | transcripts | captured | commercial-launch 1.1; docs/platform.md "The addresses"; ADR 0011 |
| R38 | 2026-12-20 | "it will be ip/ops/ if no domain traversable ... we will recommend cloudflare and setup an affiliate link for them to ride off" | transcript 2026-12-20 | the address captured (ADR 0011); the referral link added here | platform-foundations D10 (proposed); playback `rec-c` |
| R39 | 2026-12-21 | "integrations with known third party vendors especially cloudflare. That means clear separation between ops and the users own cloudflare/devspace/hub" | transcript 2026-12-21 | captured | POA&M 96, 97; cloud-edition C15 |
| R40 | 2026-12-21 | "cloudflare, namecheap, godaddy, porkbun ... normalized and boring and predictable ... lets the user watch and learn" | transcript 2026-12-21 (mid-turn) | captured | POA&M 101; patterns/integration.md |

### C. Claim, onboarding, identity and staff

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R41 | 2026-12-06 | "I also need to be able to have the managed hosting commercial version started getting built so i can deploy and test daily as a customer ... on tx-infra-dev tx-infra-prod" | transcript 2026-12-06 (mid-turn); memory: devagotchi-application-before-cloud | captured | cloud-edition "Decisions of 2026-12-06", C17 |
| R42 | 2026-12-07 | the commercial release to Texas first; the solo test later on a new Incus instance on platinum; no release tag "until we have a true baseline" | memory: devagotchi-commercial-first-2026-12-07 | captured in part | roadmap D3 (no tag); the POA&M's priority; the solo test's host is in the memory note only |
| R43 | 2026-12-19 | "i am working on the same server that will eventually become the production" (as docs/product.md quotes it) | transcript 2026-12-19; repo: docs/product.md | captured | docs/product.md intent 2; the POA&M's "The preview server" |
| R44 | 2026-12-22 | "I will have a strong vm dedicated to this as it will be our main homebase" | transcript 2026-12-22 | captured | playback D3 |
| R45 | 2026-12-10, 12-11 | "if I am a staff member I should be able to view myself as a customer even"; the admin panel "via a link that appears only for those with the proper role(s)" | transcript 2026-12-11; memory: devagotchi-roles-and-build-not-audit | captured | playback 2.2; POA&M 76, 79 |
| R46 | 2026-12-12 | "on my top right avatar usermenu I will also see the ability to click on Cloud Admin which will also provide the ability to go back to normal customer view" | transcript 2026-12-12 | captured | launch-ui L11 (playback 2.1 step 7) |
| R47 | 2026-12-12 to 12-22 | "the built in admin/password that is required to be changed on login" (12-12); "the built in password is pointless" (12-19); "the real goal is the default password saved and then their master account created" (12-22) | transcripts; repo: commercial-launch.md | captured, the latest holding; the 12-19 statement contradicted by a later one | POA&M 87; ADR 0020 (draft); playback D2 lists the files still saying otherwise |
| R48 | 2026-12-22 | "the AI should paste this link"; "it is one hour life"; "easy for the AI to trigger a new claim instance" | transcript 2026-12-23 UTC; memory: claim-link-may-be-shared (24 hours) | captured; the note's 24 hours contradicted by the later one hour | POA&M 86, 87, 109 |
| R49 | 2026-12-22 | "accepts username or email but we require both, first and last name, email, over 18 years of age, 16 for free tier" | transcript 2026-12-22 | captured | POA&M 87; playback D12 |
| R50 | 2026-12-22 | "We want to not waste my time rushing to claim something ... because it never supported other users or ability to have our users signup or accept invite codes" | transcript 2026-12-22; memory: claim-only-when-it-serves-others | captured | POA&M 77, 87; playback 2.1 step 6 |
| R51 | 2026-12-22 | "once we get the app initially setup we can have it so the app asks if they want to have an account propogated" | transcript 2026-12-23 UTC | captured | POA&M 87 (ADR 0006) |
| R52 | 2026-12-22 | "the google auth that will use the same one that is for shippin ... if they choose username and password first and then google auth later it just offers to link them" | transcript 2026-12-22 | the shared Google captured (playback D6); the linking added here | identity.md "Risks and approved decisions" |
| R53 | 2026-11-15 | "Nomen is the product but the auth will be our auth.shippin.ai that has google auth app and github oauth app" | transcript 2026-11-15 | added here | identity.md "Risks and approved decisions" |
| R54 | 2026-11-17 | "it will offer the default auto key claim but also the google auth to create a new account on shippin.ai nomen auth which can also be replaced with their own or offered with their own, as well as just turned off" | transcript 2026-11-18 UTC; memory: devagotchi-product-vision | captured | ADR 0006 (three postures); editions.md rule 5; plugins "First connect" |
| R55 | 2026-11-14 | "I ALSO OFFERED TO HAVE SHIPPIN.AI AVAILABLE FROM DEPLOYMENT THAT CAN BE TOGGLED OFF SO GOOGLE AUTH IS ALWAYS AVAILABLE" | transcript 2026-11-14 | captured | editions.md (the Sign in with Shippin card's switch) |
| R56 | 2026-12-07 | "TAKE ADOBE ... ADOBE LOGIN EXISTS AND IS AVAILABLE TO ENABLE FOR EACH"; "I WANT DEVAGOTCHI TO BE DEVAGOTCHI BY ITSELF ... AND ALSO WORKING WITH NOMEN" | transcript 2026-12-07 | captured | ADR 0006; identity.md |
| R57 | 2026-12-17 | "grainular roles by major taxonomy role is how I am assuming the industry standards are" | transcript 2026-12-17 | captured | commercial-launch 3.5; platform-foundations D4, D5 |
| R58 | 2026-12-21 | "I can assign certain staff to impersonate, properly identify the ticket, and and why"; "Users can configure and manage and admin/superadmion their own org/space" | transcript 2026-12-21 | captured | platform-foundations R5 (`support:act-as`: a ticket id and a reason); commercial-launch 3.5 (customer roles) |

### D. Measurement, telemetry, flags and roles

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R59 | 2026-12-05 | telemetry: "really consider requiring it if possible where we walk the gray line for GDPR"; "We get telemetry data from the server and the plugin"; "the more users share the more we better the experience ... can offer bettter free limits" | memory: devagotchi-product-vision (the first); transcripts 2026-12-05 (the others) | captured | docs/telemetry.md (another build's file, not changed here) |
| R60 | 2026-12-19 | "I need to be able to get stats on deployed instances that are self-managaged" | transcript 2026-12-19 | captured | docs/product.md intent 5; POA&M 62 |
| R61 | 2026-12-16 to 12-22 | "a product that has RBAC enforced UI that I can have for measurements" (12-19); "measurements that are either feature flags or RBAC enforced when best practice" (12-22) | transcripts | captured | docs/product.md intent 6; POA&M 39, 64, 110 |
| R62 | 2026-12-21, 12-22 | "while we collect anonymous userdata purely on the application itself" (12-21); "are we ensuring that UI that should be feature flagged vs RBAC enforced properly created? ... we then anonyous the user itself but collect their stats and metadata" (12-22) | transcripts; memory: product-insight-pseudonymous-stats | being captured elsewhere | ADR 0027 (proposed, on main since 09b6fc96), with `.ai/ops/patterns/measurement.md` and docs/telemetry.md (another build); not changed here |
| R63 | 2026-12-22 | "proper efficient logging, signals being consistently built and the envelopes with metadata ... so we can collect user data of the product for those that deploy the solo/founder" | transcript 2026-12-23 UTC | captured | POA&M 36 to 38, 70 (M3's observability); 62 |
| R64 | 2026-11-17 to 12-09 | "a true dev build that allows me to track our toolcallijng" (11-17); "an internal build where we have the ability to toggle dev stats for tracking hops" (12-02); "the internal build for progressing and have clear dev information and measurements" (12-09) | transcripts | captured | roadmap "Internal (I)"; program step 8 |
| R65 | 2026-12-17 | "the hops or Took Hops what the hell kind of label is that ... we should be able to have these as tooltips"; "enable advance logging whern necessary" | transcript 2026-12-17 | captured | commercial-launch 8.5 |
| R66 | 2026-12-20 | "dev tools that allow us to start truly having easily to abosrb UI for measurements and tracking our last session of parallel agents and optimizing the .md files" | transcript 2026-12-21 UTC | captured | POA&M 89 |
| R67 | 2026-12-07 | "dashboards be able to clearly show us measuremments where we see clearly all users and then ... our shared users and t hen our dedicated customers" | transcript 2026-12-07 | captured | cloud-edition C18; playback M3 |
| R68 | 2026-12-12 | "ability to add google adsense or track it all ourselves and the AI plugins marketplace data" | transcript 2026-12-12 | captured | launch-ui.md; POA&M 71 |

### E. Desktop Commander, machines and platforms

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R69 | 2026-11-14 | the free version is "DESIGNED FOR ONE DEV TO DEPLOY ON THEIR VM ... HAVE AT MINIMAL EVERY ... CAPABILITY AND PROCESS FROM DESKTOP COMMANDER" | transcript 2026-11-14 | captured, widened on 2026-11-20 to one environment with local users | editions.md "Current clarification: 2026-11-20"; docs/product.md "Editions" |
| R70 | 2026-11-16, 11-18 | "this needs to be properly hosted likely on linux/arm but then support windows/android/linux/arm64"; the hub on Linux only, machines on Windows, Linux and macOS | transcript 2026-11-17 UTC; memory: devagotchi-product-vision | captured | docs/product.md "Where it runs" |
| R71 | 2026-12-04 | "we need to have linux, mac, windows, for the connected machines the server is ubuntu linux but the tools need to properly be aligned to their architecture" | transcript 2026-12-04 (mid-turn) | captured | POA&M 61, 80 |
| R72 | 2026-12-05 | "fully UI driven properly having a rich visual experience but we employ the latest optimizations so it loads fast"; "as if they where lazy and running as admin but we have taken the time to author and provide that experience in a secure manner" | transcript 2026-12-05 | captured | docs/product.md "The experience it must give" |
| R73 | 2026-12-09, 12-16 | "including ability to do PDF"; "competing with desktop commander, pdf, the phone/browser window for approvals" | transcripts | captured | roadmap "Documents"; desktop-commander-gaps.md; POA&M 80 |
| R74 | 2026-12-01 | "tricks like convert pdf to png and then send to AI and we want devtools that properly have components display the dev information token processing" | transcript 2026-12-01 | the token figures captured (roadmap "Ops"); the PDF-as-image idea found in no live plan: for the operator | none |
| R75 | 2026-12-19 | "always available via wan where we can remind them to enable their phone devagotchi app"; "those systems run installs to setup those instances properly as devspaces"; "conversations with other instances of itself" | transcript 2026-12-19 | captured | docs/product.md intents 14 to 16; POA&M 73 to 75 |
| R76 | 2026-12-06 | "Close C6, C7, C8 and C10. Then run C11 and C12 on your own hub. Build the in-chat views (A10) ... and then do the harness ... that better be quality visuals that will alllow me to create quality social content when announcing the initial alpha" | transcript 2026-12-06; memory: devagotchi-order-after-telemetry | the order captured; the harness and its visuals added here | commercial-launch 6.3; playback `rec-g` |

### F. The phone

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R77 | 2026-11-18 to 12-22 | "true tailored experience for the ... phone I have android" (11-18); "install the apps mobile to their android and eventual apple" (12-19); "android for now" (12-22) | transcripts | corrected here: POA&M 14 and mobile P2g ask for both phones at once | mobile "Which phone first"; docs/product.md "Where it runs"; playback `rec-b` |
| R78 | 2026-12-19 | "the phone as a true assistant, and give the user the abiltiy to naturally tune what triggers ... grant scopes that can include an experimental full access per project only global we make them work for it" | transcript 2026-12-19 | captured | POA&M 11 to 13; mobile A1 to A3 |
| R79 | 2026-12-19 | "the phone should have tailored mobile experiences for staff and users"; the gestures; "after 3 failures they have to get help from another" | transcript 2026-12-19 | captured | POA&M 81 to 83; mobile T1 to T3; agenticff-factory-flow F18 |
| R80 | 2026-12-19 | "the mobile PWA for proper true mobile with local workers for cache and synch" | transcript 2026-12-19 | captured | mobile's offline rows; ADR 0002 |
| R81 | 2026-12-14 | "the plugin, and the phone both are reporting to the same exact end point and session ... it simply just states Machinde XXXX has responded" | transcript 2026-12-14 | captured | ADR 0008 (proposed) |
| R82 | 2026-11-09, 11-10 | "approve it based on their settings" with "their biometics or faceid or pin"; "a tailored email for backup and SMS will be researched" | transcripts | captured | one ask on every surface (launch L13); platform-foundations D8 (SMS) |
| R83 | 2026-12-22 | "the tailored mobile experience that was more of a portal/tunnel for all of our services and frontierAI to integrate with our chat overlay" | transcript 2026-12-23 UTC | captured | ADR 0019 (accepted 2026-12-22); POA&M 131, 132 |

### G. Plugins and AI clients

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R84 | 2026-11-18 | "the plugin for devagotchi needs to exist for visualstudio, codex, claude, terminal/cli or claude desktop chatgpt desktop. The intent is to have the UI stored on the users machine" | transcript 2026-11-18 | captured | plugins G11 to G14; editions.md |
| R85 | 2026-11-18 | "that plugin for claude and codex/chatGPT need to properly be installed once and then properly triggering notifications"; "The app needs to have UI for update notification the plugin should be able to tell them" | transcript 2026-11-18 | captured | POA&M 16, 17, 58 |
| R86 | 2026-12-11 | "offer them in the official AI marketplace for muse, grok, claude, codex" | transcript 2026-12-11 (mid-turn) | captured | plugins G6, G9 and the receipts of 2026-12-11 |
| R87 | 2026-12-14 | "We have the plugins eventually offered on the marketplace that based on their endpoint knows if its commercial or self-hosted" | transcript 2026-12-14 | captured | editions.md "How the plugin tells them apart" |
| R88 | 2026-11-29, 12-05 | "we register the user default free account with the email that frontierAI is signed up with ... evolve and grow that account to MFA and machine identities"; "clear custom links that will cause the official plugin to install and connect to their node" | transcripts | captured | plugins F3, F6; POA&M 100 |
| R89 | 2026-12-19, 12-22 | "We want to have it clearly defined and configured where we have plugins for devagotchi as an app and then plugins for AI"; "this has to be built modular plugnplay" | transcripts (mid-turn, and 2026-12-22) | added here; where Devagotchi's own plug-ins live is for the operator | plugins "Risks and approved decisions" |
| R90 | 2026-12-19 | "we have the plugin have sqlite to synchronize with their account space we host for them" | transcript 2026-12-19; repo: docs/product.md | captured; plugins G12 corrected here | POA&M 72; plugins G12 |
| R91 | 2026-12-21 | "should we have sqlite work with the plugin and be bi-directional or should we not even wate with sqlite rather have them be unique per agent stores" | transcript 2026-12-21 (mid-turn) | for the operator to decide (recommended: ADR 0002's shape) | plugins G12 |
| R92 | 2026-11-18 | "a turso that we are forking ... as you grow you first would use LiftOffDB starter, then managed, then advanced" | transcript 2026-11-18; memory: liftoffdb | captured, open | editions.md "Open, not a commitment"; plugins G12 |
| R93 | 2026-11-18 | "Plugin should allow UI to be triggered by local signals and that capture our lessons learned working with AI ... tests - triggers at the very least a factoid" | transcript 2026-11-18 | captured | plugins G13 |
| R94 | 2026-12-14 | "when a user has secrets we will ask would you like to activate your free tier of Vaultix. Then they can save UI to the local plugin for vaultix which will bi-directional sync and import from lovable.dev if possible, infisical, and google drive" | transcript 2026-12-14 | added here | connections X12; playback `rec-e` |

### H. AgenticFF, the AI gateway and chat

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R95 | 2026-11-29 | "the agenthub that is suppose to be also an AI gateway"; AgenticFF built "so any premier frontier subscription services and openAI compatible for local/custom" | transcripts 2026-11-29 | captured | program step 7b; roadmap "Connections: the AI gateway" |
| R96 | 2026-12-03, 12-04 | Porta is "its entire own crate that eventually will be part of rrflow"; "Yes I have bifrost getting setup as porta for us while we get the rust bersion established" | transcript 2026-12-04; memory: devagotchi-product-vision, devagotchi-focus-core-flow | added here (one line in the playback before) | connections X11; chat-space's head; playback `rec-d` |
| R97 | 2026-12-04 | Devagotchi "gets deployed on a ubuntu server", the person's "local MCP now available via the plugins", "the UI that helps the chats so when a plan is made its a separate component and the UI is local so efficient" | memory: devagotchi-focus-core-flow | captured | plugins G3, G11, G12, F1, F2 |
| R98 | 2026-11-30, 12-21 | "our custom chat that allows the user to share context and work with multiple subscriptions in one shared state chat"; "a unique chat space ... differnt frontier and local AI chat and work together in structured channels" | transcripts | captured | chat-space.md; POA&M 102 |
| R99 | 2026-12-22 | "the chat overlay where clyffy can be configured" | transcript 2026-12-22 | captured | POA&M 117 (batch C) |
| R100 | 2026-11-10, 11-29 | "I have rroflow.ai which is my signal manager for AI/sentry for AI"; "We have eventually a meemory engine rrflow and the signal system for AI rroflow" | transcripts | captured as deferred | .ai/product/archive/product-and-platform-plan.md D12; ADR 0005; cloud-edition "The suite around the service" |
| R101 | 2026-11-20 | "the doorway/entract for our lovable.dev/custom tailored AI devspace for vibe coders wanting to become context engineers" | transcript 2026-11-20 | captured | program.md §1 "Scope of the first release" |
| R102 | 2026-11-18 | "user starts a new project devagotchi prompts the user want new project under devagotchi?"; set up once, "Instead of having to do it over and over and over" | transcript 2026-11-18 | captured | editions.md "What Devagotchi is for" |
| R103 | 2026-11-10, 11-17 | "having tickets get auto generated per project from scanning the projects folders"; "PYTHON SCANS TO OFFER DYNAMIC COMPONENTS THAT OFFER EASY TO IMPORT TICKETS" | transcripts | captured in part | connections X8 (c): a board started from a project's README and TODOs |
| R104 | 2026-11-11 | "when a note is left for another AI it pings them to read it but we want this rate limited" | transcript 2026-11-11 | captured | POA&M 58; plugins G4 |

### I. The UI and the site

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R105 | 2026-11-23 | the UI rules: Style Dictionary, ColdLight, primitives first, variants with the code, an SEO-friendly landing | repo: operator-rules.md | captured | operator-rules "The UI"; ADRs 0012 to 0019 |
| R106 | 2026-12-12, 12-15 | "The colors should be #A8370B 68E4AD C5EF5D E66570" (12-12); "#CCFC93 will be our light gradient" (12-15) | transcript 2026-12-12; memory: devagotchi-ui-requirements | captured; the 12-12 ember contradicted by the later spring | patterns/ui.md U14 to U19 |
| R107 | 2026-12-15 | "MCPL baked in so machine code and AI both work as one"; "the chat was to be real overlay that existed at all times"; "light and dark but never white" | transcript 2026-12-15 | captured | patterns/ui.md U17 to U19 |
| R108 | 2026-12-20, 12-22 | "the typography itself has a physics effect and color change"; "gamifiy the whole experience to some degree while keeping it tasteful"; "one section with retro/vector and then the other part of the section glass/cyber" | transcripts | captured | ADRs 0014 to 0016 (accepted 2026-12-22) |
| R109 | 2026-12-22 | "DYNAMIC UI LIBRARY I CAN LATER EXTRACT AND COMBINE WITH OTHERS TO CREATE A REUSABLE COMPONET LIBRARY FOR ALL OFO UR PROJECTS" | transcript 2026-12-22 (mid-turn) | captured | POA&M 103 |
| R110 | 2026-11-16 | "the video was suppose to be converted into a smooth interactive series of events the user can trigger onclick or after 3-4 seconds it will change to the next" | transcript 2026-11-16 | added here (no live plan held it) | commercial-launch 7.1 |
| R111 | 2026-11-11 to 12-19 | "fix the landing page to be SEO optimized" (11-11); "its not even representing the actual landing page at all nothing is honest anymore or aligned" (12-19) | transcripts | captured | POA&M 65, 71; docs/product.md intent 8 |
| R112 | 2026-12-21, 12-22 | "have the site be proper blog"; "take advantage of my ACF PRO design notes ... clear guides and how tos and youtube instructional videos and remotion videos"; "the site, the blog, about us privacy" | transcripts | captured; About us has no item (playback D13) | commercial-launch 7.3; POA&M 99, 42 |
| R113 | 2026-12-11 | "datamaestro will represent all of the postgres (think supabase but friendlier) UI that never brings the keys back to teh frontend but properly saves to vault on postgres, and has pgvector" | transcript 2026-12-11 | added here | commercial-launch 2.3; playback `rec-f` |
| R114 | 2026-12-12 | "a true panel that has a left menu that has primary taxonomy that then has nested sub routes"; "dashboard charts over and over" | transcript 2026-12-12 | captured | patterns/ui.md U21; POA&M 50, 110 |
| R115 | 2026-11-30 | "We want to have the fonts properly included with the package and I have a fonts.zip somewhere with a massive collection" | transcript 2026-11-30 | captured in part: the documents' font pack; the collection itself is for the operator | roadmap "Documents" |
| R116 | 2026-12-15 | "you should be able to have an extension that allows me to see these images inside our dev experience via vscode" | transcript 2026-12-15 | captured differently: Storybook at a staff-only address (POA&M 130); a VS Code view of the boards has no item | POA&M 130 |

### J. How the plans are kept

| # | Date | The operator's words | Source | Status | Where it lives now |
|---|---|---|---|---|---|
| R117 | 2026-11-18 to 12-22 | "the context generated is properly linked and employing latest tricks and practices to prvent context rot" (11-18); "the notes, the ADRs all suppose to be named consistent for predictability and organized under .ai" (12-21) | transcripts; repo: ADR 0025 | captured | ADR 0009; ADR 0025 (accepted 2026-12-22) |
| R118 | 2026-12-22 | "acceptd": ADRs 0012 to 0019 and 0021 to 0025 accepted, each with its open choices answered | repo: commit `d31541cc` | recorded here | each ADR's "Accepted with"; the playback's section 3 and D4, D8, D9 |
| R119 | 2026-12-22 | "this was all discussed and needs tobe properly organized and interwoven for ensuring my plans are being recovered and captured" | transcript 2026-12-23 UTC (mid-turn) | this document | the homes above |

## The playback's proposed items

| Label | What | Milestone | Its home |
|---|---|---|---|
| rec-a | the premium tiers as plan entitlements: a chosen name, self-branding | M6 | cloud-edition decisions 3 and 6 |
| rec-b | Android's receipt in M2; the iPhone's after it | M2 | mobile "Which phone first" |
| rec-c | Cloudflare recommended with a referral link | M6 | platform-foundations D10 |
| rec-d | Porta behind AgenticFF's gateway, Bifrost first | after M6 | connections X11 |
| rec-e | Vaultix offered from Devagotchi | after M6 | connections X12 |
| rec-f | DataMaestro, the whole Postgres from Cloud Admin | after M6 | commercial-launch 2.3 |
| rec-g | the benchmark harness and its visuals for the alpha's announcement | after M6 | commercial-launch 6.3 |
