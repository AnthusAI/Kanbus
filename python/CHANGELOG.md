# CHANGELOG

<!-- version list -->

## v0.42.0 (2026-12-13)

### Bug Fixes

- Drop unneeded return in kbsc embedded asset fallback
  ([`cf96b18`](https://github.com/AnthusAI/Kanbus/commit/cf96b1888ad4539c9297c7d35c6344ca072ef52e))

- Kbsc never falls back to missing dist dir when assets are embedded (kbs-c783fb)
  ([`a4f3998`](https://github.com/AnthusAI/Kanbus/commit/a4f39984a2f1b0c460a9f7eb4db654db32e65bb1))

- Reject external_projects in configuration instead of migrating it
  ([#588](https://github.com/AnthusAI/Kanbus/pull/588),
  [`390de18`](https://github.com/AnthusAI/Kanbus/commit/390de18d15a76ca52f9918943f9c9ba2d93d6338))

- **ui**: Keep place on collapse and selection across stacked layout changes
  ([`acd5b95`](https://github.com/AnthusAI/Kanbus/commit/acd5b95deee35d63900f0c5eeca7f4b02fdecc12))

- **ui**: Let the accent bar shrink so a long id cannot widen the card
  ([`8a9cc8d`](https://github.com/AnthusAI/Kanbus/commit/8a9cc8d348bbfaa2c79992025d807167fe15f543))

- **ui**: Reset near end reports when the query changes
  ([`834e60c`](https://github.com/AnthusAI/Kanbus/commit/834e60cd608830a02e42ec6cef1227210442a62c))

- **ui**: Wrap long card titles inside cards in the columns layout
  ([`8d2e008`](https://github.com/AnthusAI/Kanbus/commit/8d2e008ead81d83ee591d00e65c8b9adfe649022))

### Build System

- Make build fails early on old cargo and missing console bundle (kbs-c783fb)
  ([`68e624c`](https://github.com/AnthusAI/Kanbus/commit/68e624c57e65a309056146de82f7c37749a46a62))

- **deps-dev**: Bump black from 26.3.1 to 26.10.1 in /python
  ([#401](https://github.com/AnthusAI/Kanbus/pull/401),
  [`954b147`](https://github.com/AnthusAI/Kanbus/commit/954b147a863ea5d736e95f80bc10ec134c676d85))

### Chores

- Check methodologies are identical and Rust CLI tree is in the reference
  ([#587](https://github.com/AnthusAI/Kanbus/pull/587),
  [`852d99e`](https://github.com/AnthusAI/Kanbus/commit/852d99e3cec3bd2c18e35e5277092abd2829a3dc))

- Close kbs-c783fb
  ([`5cbb40c`](https://github.com/AnthusAI/Kanbus/commit/5cbb40cda20d3e62ca2f754bd9c13eadbfdffdfa))

- File kbs-c783fb misleading embedded-assets 500
  ([`7185f1b`](https://github.com/AnthusAI/Kanbus/commit/7185f1b221d583371960ee5dc4d01d6aafe035d1))

- Remove AWS identifiers from tracked files
  ([`a81b23c`](https://github.com/AnthusAI/Kanbus/commit/a81b23c9068b47eaebf47c9eaf43b681e550cf77))

- Shrink agent docs under 25 KB and make setup agents a no-op
  ([#587](https://github.com/AnthusAI/Kanbus/pull/587),
  [`852d99e`](https://github.com/AnthusAI/Kanbus/commit/852d99e3cec3bd2c18e35e5277092abd2829a3dc))

- **board**: Close kbs-12337d66 (PR #587)
  ([`c08c44c`](https://github.com/AnthusAI/Kanbus/commit/c08c44c23e59859067dc6bb0c0cd6b7191aea835))

- **board**: Close kbs-c8a17dab (PR #589)
  ([`60e9a93`](https://github.com/AnthusAI/Kanbus/commit/60e9a93c81d7f214732757cf12878bd8b98cc1b0))

- **board**: Close kbs-e7b8ceab (PR #588)
  ([`0cda98e`](https://github.com/AnthusAI/Kanbus/commit/0cda98e3fb9dce479093ae6a15b988bf62288107))

- **board**: Resolve the six sub-tasks under closed parents (3 closed as delivered, 3 kept)
  ([`b07810b`](https://github.com/AnthusAI/Kanbus/commit/b07810b11dbfc98e2c6aa2e9b3116eb0cf65059b))

- **ci**: Match the main ruleset file to the live ruleset
  ([`47250e9`](https://github.com/AnthusAI/Kanbus/commit/47250e97d498f708be08220b1dd3114da88dbfec))

- **console**: Drop unused collectDescendants import
  ([`82d4e6d`](https://github.com/AnthusAI/Kanbus/commit/82d4e6d79f6e1207e379c724e44d136423895754))

- **deps**: Bump actions/checkout from 4.3.1 to 7.0.1
  ([#482](https://github.com/AnthusAI/Kanbus/pull/482),
  [`aa0109b`](https://github.com/AnthusAI/Kanbus/commit/aa0109ba46540dd771187c88a93cf548bda0be8b))

- **deps**: Bump anthus-footer in /apps/kanb.us
  ([#477](https://github.com/AnthusAI/Kanbus/pull/477),
  [`c595270`](https://github.com/AnthusAI/Kanbus/commit/c59527044b37e36186113d01d525f493ffdb5ea3))

- **deps**: Bump marked from 17.0.3 to 18.1.1 in /packages/ui
  ([#476](https://github.com/AnthusAI/Kanbus/pull/476),
  [`af38f3f`](https://github.com/AnthusAI/Kanbus/commit/af38f3f0746a55a95b7dd535b22380c8a3662ee5))

- **docsite**: Bump Papyrus to 6.10.0 ([#578](https://github.com/AnthusAI/Kanbus/pull/578),
  [`3e4b526`](https://github.com/AnthusAI/Kanbus/commit/3e4b52686772ad114ea9fd5b629f48c8367407b5))

- **kanbus**: Close near-end, theming and flaky wait fix; start console on phones
  ([`93c7f51`](https://github.com/AnthusAI/Kanbus/commit/93c7f51b10dfd6496106ba3a6baecc56ca3d86f1))

- **kanbus**: Close stacked layout core and note review findings for theming
  ([`209e845`](https://github.com/AnthusAI/Kanbus/commit/209e845f457fcf7056cc00b5766f03a6cc42bcb0))

- **kanbus**: Close stacked layout epic after ui-v0.5.1
  ([`e003295`](https://github.com/AnthusAI/Kanbus/commit/e003295ff8c62fc38198f02bd5c31a1cb7cee53b))

- **kanbus**: File Biblicus 0.40 findings ([#523](https://github.com/AnthusAI/Kanbus/pull/523),
  [`1c092bd`](https://github.com/AnthusAI/Kanbus/commit/1c092bd0c25ab30124e7b44c82ab75b0bd5a25a8))

- **kanbus**: File stacked board layout epic
  ([`5229ec6`](https://github.com/AnthusAI/Kanbus/commit/5229ec61486795abe21bc572825bc49aed5006df))

- **kanbus**: Link stacked board layout dependencies
  ([`c6fc183`](https://github.com/AnthusAI/Kanbus/commit/c6fc183284cd5fb5014ecfd8f84f53f3e585ee04))

- **kanbus**: Record kbsc bind host decision on kbs-e47401
  ([`0da5e5b`](https://github.com/AnthusAI/Kanbus/commit/0da5e5bff683f4058a366fe5ef938e0f4e85cdb0))

- **kanbus**: Record ruleset decision on kbs-e47401
  ([`081af22`](https://github.com/AnthusAI/Kanbus/commit/081af22256ec6125cb1556053475a0a8e536c8c2))

- **kanbus**: Set stacked layout breakpoint to 600 so landscape phones keep columns
  ([`42e048f`](https://github.com/AnthusAI/Kanbus/commit/42e048fcf6b4d53a1713940a5fd6ada790ebdc4c))

- **kanbus**: Start near-end callback
  ([`f4d4d1a`](https://github.com/AnthusAI/Kanbus/commit/f4d4d1ab7b9c824227955096179aabcec9bf0830))

- **ui**: Release @kanbus/ui 0.5.0 with the stacked board layout (kbs-069530)
  ([`70d0a91`](https://github.com/AnthusAI/Kanbus/commit/70d0a91937cc2263ee3f41c99eaf524b978d3866))

### Continuous Integration

- Move macOS runners from macos-14 to macos-15 ([#580](https://github.com/AnthusAI/Kanbus/pull/580),
  [`75bc4e8`](https://github.com/AnthusAI/Kanbus/commit/75bc4e8b5430b8940be568a5cd08c9d8a0bcd305))

- Pin Linux runners to ubuntu-24.04 ([#579](https://github.com/AnthusAI/Kanbus/pull/579),
  [`1fa6de9`](https://github.com/AnthusAI/Kanbus/commit/1fa6de9384c30c362e9182849915d077ee08821d))

- Pin platform-ci reusable workflows by commit SHA
  ([`728f314`](https://github.com/AnthusAI/Kanbus/commit/728f314ecb1d42a46f969055c445aaa44608a2a8))

- Pin Playwright workflows to ubuntu-24.04
  ([`a85f195`](https://github.com/AnthusAI/Kanbus/commit/a85f195267c7e622ad4cbab8b6e7a9244527bbf9))

### Documentation

- Regenerate the CLI reference with the pinned click
  ([#589](https://github.com/AnthusAI/Kanbus/pull/589),
  [`2513050`](https://github.com/AnthusAI/Kanbus/commit/2513050433b6a3e7773a6053c750048aaed62caa))

### Features

- Create --project and new_issue_project routing for virtual projects
  ([#589](https://github.com/AnthusAI/Kanbus/pull/589),
  [`2513050`](https://github.com/AnthusAI/Kanbus/commit/2513050433b6a3e7773a6053c750048aaed62caa))

- **console**: Fit toolbar and issue detail to phone widths
  ([`e162d82`](https://github.com/AnthusAI/Kanbus/commit/e162d8288c8265b279cc2cc1068dd70e64c0ce2c))

- **console**: Listen on all interfaces by default and reject invalid CONSOLE_HOST
  ([`9817907`](https://github.com/AnthusAI/Kanbus/commit/98179075ce443ca3cb46f75057b2265f5a2d7ee5))

- **ui**: Add onColumnNearEnd for hosts that page issues by column
  ([`a62fe09`](https://github.com/AnthusAI/Kanbus/commit/a62fe09456290254321789b4c7cf288925c81039))

- **ui**: Stacked board layout below a viewport width
  ([`c152f08`](https://github.com/AnthusAI/Kanbus/commit/c152f08f0ab8308a53c75b14e9d115b993903b28))

- **ui**: Style the stacked board across themes with 44px section headers and side gutters
  ([`2df0c57`](https://github.com/AnthusAI/Kanbus/commit/2df0c57e09851865e0e54da7cc2d827d99e088aa))

### Testing

- **console**: Check the collapsed header width per board layout
  ([`fa79179`](https://github.com/AnthusAI/Kanbus/commit/fa79179033b01dcc9602188464b8187c5c98e692))

- **console**: Keep probing when a nearby port answers with non-HTTP (kbs-881aeb)
  ([`37dabe6`](https://github.com/AnthusAI/Kanbus/commit/37dabe6a79ea376fedf7df0e12bac122dab80819))

- **console**: Only count elements that can scroll in the toolbar check
  ([`1cda64c`](https://github.com/AnthusAI/Kanbus/commit/1cda64c44011a99a4846628d584816e64b8fb6f7))

- **console**: Run the horizontal scroll scenario at a width that keeps columns
  ([`825f8d5`](https://github.com/AnthusAI/Kanbus/commit/825f8d584786918c48a0091997eb1c81845397b6))

- **ui**: Drop the one-time columns baseline
  ([`896ccd6`](https://github.com/AnthusAI/Kanbus/commit/896ccd6660990e65e374f68ab3a63ffe911bb8bd))


## v0.41.0 (2026-10-26)

### Bug Fixes

- Honour KANBUS_NON_INTERACTIVE in Rust and inventory KANBUS_* variables
  ([`c7dc5e2`](https://github.com/AnthusAI/Kanbus/commit/c7dc5e251e7861288b47947c0ce842ab3c97743a))

- Keep test switches out of release builds
  ([`5853857`](https://github.com/AnthusAI/Kanbus/commit/58538571250f8adb957966be92f0ac91b4145b71))

- Make kbs and kanbus write identical files in the parity lane
  ([`5440ee1`](https://github.com/AnthusAI/Kanbus/commit/5440ee12d84d948404e1c8acdb9dfd100b7bc718))

- Refuse setup agents prompt without a TTY in Rust
  ([`afd0e21`](https://github.com/AnthusAI/Kanbus/commit/afd0e21531e0f4e82f930a1e0a1049a2981fd3e5))

- Remove the ai_credentials environment race
  ([`cba0703`](https://github.com/AnthusAI/Kanbus/commit/cba07035e3bf44267f43c8516873f3aaec46b4b9))

- **hooks**: Bound Rust hook output draining by the hook timeout
  ([`9196d6b`](https://github.com/AnthusAI/Kanbus/commit/9196d6b7e27e6ac47f58a24a6403ad356058e3d7))

- **hooks**: Enforce hook timeouts while writing stdin and draining output
  ([`680eb15`](https://github.com/AnthusAI/Kanbus/commit/680eb15c1b7c9f5d85d1c7f60759aa78fb6aee40))

- **hooks**: Kill the Python hook process group on timeout
  ([`7d2c2d5`](https://github.com/AnthusAI/Kanbus/commit/7d2c2d5f7ad9ea2980fa91543d26eb516d4df6b9))

- **router**: Process groups, reaping, timeouts and resilient watch
  ([`7da91b1`](https://github.com/AnthusAI/Kanbus/commit/7da91b1c3cfa7fde2e6b338de3b446d1217d59fe))

- **router**: Prune worktrees, stop copying credentials, shared redaction, TLS for mutex
  ([`0bba8d1`](https://github.com/AnthusAI/Kanbus/commit/0bba8d1abe6b54e96f6d8ccc4948e082db575609))

- **router**: Remove the temp-directory fallback for the worktree root
  ([`9f1ffc7`](https://github.com/AnthusAI/Kanbus/commit/9f1ffc78f6418cd286e22047a75f970bea931798))

### Chores

- Finish repository hygiene
  ([`51063cc`](https://github.com/AnthusAI/Kanbus/commit/51063cc16f170781a3da9c02d464449adec91cfd))

- Pin papyrus-newsroom 5.12.0 and anthus-markus 0.13 range (PPY-a55f75)
  ([`618e332`](https://github.com/AnthusAI/Kanbus/commit/618e3324e52031f3fd24cb8d0e5efd05528ede71))

- **cloud**: Drop gitignore entry for removed infra/cloud
  ([`e652601`](https://github.com/AnthusAI/Kanbus/commit/e652601b997e5acf9096d22be97a45f0c6a126b3))

- **cloud**: Remove legacy cloud scripts and console runtime doc
  ([`3a17d29`](https://github.com/AnthusAI/Kanbus/commit/3a17d29dc8b68013402226b784bbfaaf8492b792))

- **cloud**: Remove legacy infra/cloud CDK app
  ([`a22f26e`](https://github.com/AnthusAI/Kanbus/commit/a22f26eda3bb6e5b68211456d702afb524f97717))

- **console**: Trim runtime deps, lazy-load mermaid and MQTT, add helper tests
  ([`9ff7967`](https://github.com/AnthusAI/Kanbus/commit/9ff7967a0a731a2d58ea3f529a114608a24a3dd6))

- **kanbus**: Close App.tsx split, start blocking-I/O check
  ([`a162afa`](https://github.com/AnthusAI/Kanbus/commit/a162afa070adc841b7e66fb9201da622bab7a470))

- **kanbus**: Close blocking-I/O check, start console frontend hygiene
  ([`6c40ef8`](https://github.com/AnthusAI/Kanbus/commit/6c40ef8f89cf20a5039afbc66edb077929dbe0b3))

- **kanbus**: Close board-load remainders, start parity divergences
  ([`a1a783b`](https://github.com/AnthusAI/Kanbus/commit/a1a783b52c82c1c9d8bab3d5654ea9728eefa487))

- **kanbus**: Close console backend review kbs-29c415
  ([`e4ebdd9`](https://github.com/AnthusAI/Kanbus/commit/e4ebdd911c57dc75fa26c4785fd585295fdf3fc9))

- **kanbus**: Close daemon and realtime defaults task kbs-bbf2a6
  ([`c3d8bba`](https://github.com/AnthusAI/Kanbus/commit/c3d8bba5eef8757511f9abbce21233eb6f55c1aa))

- **kanbus**: Close documentation task kbs-76b265
  ([`be86f27`](https://github.com/AnthusAI/Kanbus/commit/be86f27f472e8c0d72fee57a0ec90ef3de2f80aa))

- **kanbus**: Close first parity batch, file the second
  ([`d7861ea`](https://github.com/AnthusAI/Kanbus/commit/d7861ea7574109f7dd67fa9ce78922e24dd9cc2a))

- **kanbus**: Close flaky ai_credentials test bug
  ([`5120a8f`](https://github.com/AnthusAI/Kanbus/commit/5120a8f9f4c633535f3603bf7aad70ed05bff768))

- **kanbus**: Close hook timeout sub-task, start test-switch gating
  ([`95601de`](https://github.com/AnthusAI/Kanbus/commit/95601de401a1405d7c4dddaee1e3a8231fa55240))

- **kanbus**: Close kbs-14a848 legacy cloud retirement
  ([`19c7239`](https://github.com/AnthusAI/Kanbus/commit/19c72395d7f3500664c4ca2fa9858b8b2e9d6691))

- **kanbus**: Close kbs-2696c3 card subtitle
  ([`42584f8`](https://github.com/AnthusAI/Kanbus/commit/42584f837d004d5f3dfd07a21df9cb6b85218eed))

- **kanbus**: Close parity divergences, mark P1 remainders blocked on Ryan
  ([`1e329ea`](https://github.com/AnthusAI/Kanbus/commit/1e329ea75d7c97c66e68512154fca17c6eddbb8a))

- **kanbus**: Close parity enforcement task kbs-eb1788
  ([`90b926f`](https://github.com/AnthusAI/Kanbus/commit/90b926fcf36bd514834a7d6d3240ee92d96767a3))

- **kanbus**: Close ProjectContext sub-task, start CLI realtime defaults
  ([`801faa7`](https://github.com/AnthusAI/Kanbus/commit/801faa73396f044263be0b3bde86d923a5705a54))

- **kanbus**: Close repository hygiene task
  ([`ceae971`](https://github.com/AnthusAI/Kanbus/commit/ceae971de255ed6065f53d05f6f7628580df9b00))

- **kanbus**: Close router process half, start credentials half
  ([`d064994`](https://github.com/AnthusAI/Kanbus/commit/d06499433e4a04ba4acc1eae18dbb98b420cc23c))

- **kanbus**: Close router process hygiene kbs-7bf31f
  ([`c99e7db`](https://github.com/AnthusAI/Kanbus/commit/c99e7dbd4bbf346640ce5d0a897023183da665c3))

- **kanbus**: Close second parity batch
  ([`f4c6620`](https://github.com/AnthusAI/Kanbus/commit/f4c66203418ceae52d30c1065116d691eaa06571))

- **kanbus**: Close test-switch gating, start ProjectContext
  ([`6f13323`](https://github.com/AnthusAI/Kanbus/commit/6f13323bcd9345d9f90cb466a619bd135e24a859))

- **kanbus**: Commit board state
  ([`17a78eb`](https://github.com/AnthusAI/Kanbus/commit/17a78eb8c821863315c009e5b6c07f899fec8b74))

- **kanbus**: Commit board state
  ([`5264d7f`](https://github.com/AnthusAI/Kanbus/commit/5264d7f0e9b5267f5d180c62e1c8877adcc9364a))

- **kanbus**: Commit board state
  ([`21d28bf`](https://github.com/AnthusAI/Kanbus/commit/21d28bfcea008d8bd2297b7934d312f3b8935a64))

- **kanbus**: Commit pending board events
  ([`beaf19b`](https://github.com/AnthusAI/Kanbus/commit/beaf19b475666eabdb2d72f6836f8158b9567ca0))

- **kanbus**: Commit redaction task event
  ([`8ff5142`](https://github.com/AnthusAI/Kanbus/commit/8ff51424af7f3b86499611d96f41e188e3b2be15))

- **kanbus**: File environment variable inventory sub-task
  ([`4a5cb73`](https://github.com/AnthusAI/Kanbus/commit/4a5cb739415507ee103bc9b7a9aeba4fa61c0f27))

- **kanbus**: File first Rust parity gap batch
  ([`ff4d3cf`](https://github.com/AnthusAI/Kanbus/commit/ff4d3cfc3f8fcc73277d1fcb725fb0407ecb6969))

- **kanbus**: File legacy cloud console code removal
  ([`ec6ce23`](https://github.com/AnthusAI/Kanbus/commit/ec6ce2335e26cf321777b7429e822928318bedd1))

- **kanbus**: File legacy secrets migration task
  ([`56f5864`](https://github.com/AnthusAI/Kanbus/commit/56f5864688df5c94a57af4783f1b705e98f003c4))

- **kanbus**: File remaining console review sub-tasks
  ([`9321a2a`](https://github.com/AnthusAI/Kanbus/commit/9321a2a4fdade316fbd273dda43521a2b8fa97f6))

- **kanbus**: File uncommitted event redaction task
  ([`4d08a6a`](https://github.com/AnthusAI/Kanbus/commit/4d08a6a9aac826466b5b220c1e6c77f4e2b3981c))

- **kanbus**: Record coordination stack deletion on kbs-14a848
  ([`9154a5b`](https://github.com/AnthusAI/Kanbus/commit/9154a5b65cd4427e9f81a8d231faada073884cca))

- **kanbus**: Record event identifier decision and close kbs-b5f3676c
  ([`b9e6b03`](https://github.com/AnthusAI/Kanbus/commit/b9e6b03e01f16ad58fe85f46b41dd80cc5eb848b))

- **kanbus**: Record legacy cloud retirement on kbs-14a848
  ([`972afc4`](https://github.com/AnthusAI/Kanbus/commit/972afc44a743ae2c33eff707c95bc29e6c3b8dd8))

- **kanbus**: Record legacy secrets findings on kbs-14a848
  ([`e6f06b1`](https://github.com/AnthusAI/Kanbus/commit/e6f06b106c3d68179370a99baaf30d1e1bd9a436))

- **kanbus**: Record legacy stack retirement plan on kbs-14a848
  ([`878cb98`](https://github.com/AnthusAI/Kanbus/commit/878cb98b6a7333de55a2947ecefb795fcff7fe04))

- **kanbus**: Record pause status on in-progress engineering review tasks
  ([`8b9285e`](https://github.com/AnthusAI/Kanbus/commit/8b9285e4559f3bc93a5c4b4ce4759be63372b5ce))

- **kanbus**: Split daemon and realtime defaults work into four sub-tasks
  ([`f2a7f04`](https://github.com/AnthusAI/Kanbus/commit/f2a7f04d44687b009d3d1ce4068709c55b1c3422))

- **kanbus**: Split router hygiene into two sub-tasks
  ([`c7a7704`](https://github.com/AnthusAI/Kanbus/commit/c7a7704856bd934a4bc77bbcdd3e962d6ff30712))

- **kanbus**: Triage engineering review P1 remainders
  ([`1ab1c0a`](https://github.com/AnthusAI/Kanbus/commit/1ab1c0a1a714469f0758457d92c69be32462785d))

### Continuous Integration

- Forbid blocking I/O in async console handlers
  ([`ed78f91`](https://github.com/AnthusAI/Kanbus/commit/ed78f911c39ca3c9975c1da555e02232486ea5ff))

### Documentation

- Pin papyrus-newsroom 5.1.0 and anthus-markus 0.13, publish sitemap.xml and a 404 page
  ([#527](https://github.com/AnthusAI/Kanbus/pull/527),
  [`497afcf`](https://github.com/AnthusAI/Kanbus/commit/497afcff8ba1d38b94a451f0a3ae7e99e933dda8))

- Pin papyrus-newsroom 5.10.0 for page actions on docs pages
  ([`be0fbeb`](https://github.com/AnthusAI/Kanbus/commit/be0fbeb3926881bdd8dc881ce5ea780f4c8e8062))

- Pin papyrus-newsroom 5.14.0 for Open-in-AI page actions (PPY-4277dd)
  ([`0730259`](https://github.com/AnthusAI/Kanbus/commit/073025980ab309ec2ea3cf760ea0567867b70bb0))

- Pin papyrus-newsroom 5.8.0 for Markdown twins, llms.txt, sitemap lastmod and robots (PPY-bcfd2d)
  ([#528](https://github.com/AnthusAI/Kanbus/pull/528),
  [`b22af0e`](https://github.com/AnthusAI/Kanbus/commit/b22af0e375c04ad2d1f62180c2282b31f8471ba3))

- Replace invalid configuration examples and validate doc YAML in CI
  ([`d637a86`](https://github.com/AnthusAI/Kanbus/commit/d637a8697b47c50da8e6675a5e49ce2264c179c2))

### Features

- CLI skips realtime discovery and daemon by default; explicit brokers publish fire-and-forget
  ([`f596bb1`](https://github.com/AnthusAI/Kanbus/commit/f596bb1369cca522929c7f336a56f3cc1914c08f))

- **ui**: Show issue subtitle under the title on board cards (0.4.2)
  ([`c0f470b`](https://github.com/AnthusAI/Kanbus/commit/c0f470b4eb7d6ccca53620c12013206f567423bd))

### Performance Improvements

- Load the board once in ready, dep add, dep tree and update --type
  ([`1d2000a`](https://github.com/AnthusAI/Kanbus/commit/1d2000aff0ea1f711eb741578b654cf9d0324406))

### Refactoring

- Build one ProjectContext per command and propagate configuration errors
  ([`342973c`](https://github.com/AnthusAI/Kanbus/commit/342973ccd8c2530110482c51e7643ced7bfaa375))

- **console**: Split App.tsx into hooks and components
  ([`5886862`](https://github.com/AnthusAI/Kanbus/commit/5886862d3b85fd1097161562345ff57310f29b65))

### Testing

- Do not debug-print command results in project context tests
  ([`a1c9ab2`](https://github.com/AnthusAI/Kanbus/commit/a1c9ab20cbffa883eb05ad772c354629f1738ac6))

- **cloud**: Remove GitHub webhook ingress spec for the retired legacy stack
  ([`9dd1dfe`](https://github.com/AnthusAI/Kanbus/commit/9dd1dfe75aa267455755f08d28c9f82f9b40d26e))

- **console**: Point source-reading steps at the extracted console modules
  ([`0e28d44`](https://github.com/AnthusAI/Kanbus/commit/0e28d44f8b181a84de622b70972424974f62fbdb))

- **console**: Read priority color variables from @kanbus/ui
  ([`376ede2`](https://github.com/AnthusAI/Kanbus/commit/376ede2a1e172fb48b95cc75b66ab4a2e3215931))

- **hooks**: Fake Popen in the hook runner unit tests
  ([`28292b5`](https://github.com/AnthusAI/Kanbus/commit/28292b5847f57a1d853acef09c2f683ca893be15))

- **rust**: Implement 22 parity steps in the Rust harness
  ([`7bdc7a3`](https://github.com/AnthusAI/Kanbus/commit/7bdc7a32ad960f2f1c69389698523d95603752c0))

- **rust**: Implement the remaining console parity steps
  ([`435d625`](https://github.com/AnthusAI/Kanbus/commit/435d625ff13e751fe97325bc86c641b577d639be))


## v0.40.1 (2026-10-21)

### Bug Fixes

- Report missing project_id only in doctor, kbsc startup and realtime commands
  ([`8000eef`](https://github.com/AnthusAI/Kanbus/commit/8000eefdc264386c030f32eec3e35bb9b0553cd1))

- **cdk**: Route PUT for board provisioning; client-route contract test
  ([`547d41e`](https://github.com/AnthusAI/Kanbus/commit/547d41e7336158d30f28a38d4eb3c23fa6e7f49b))

### Chores

- **board**: Write local home paths as ~/ in board issues
  ([`8acd2cb`](https://github.com/AnthusAI/Kanbus/commit/8acd2cbf051d59552bf368b2dd3f231f1d7869a7))

- **kanbus**: Add project_id for project-scoped realtime events
  ([`f5ab762`](https://github.com/AnthusAI/Kanbus/commit/f5ab762f5bba600ea1320288ad4a486568a15ceb))

- **kanbus**: Close realtime scoping bug and api-client gaps
  ([`578239b`](https://github.com/AnthusAI/Kanbus/commit/578239bcd979b4b18978503eabfda2dc05b7372a))

### Testing

- Give doctor configuration stubs a project_id
  ([`f7de22c`](https://github.com/AnthusAI/Kanbus/commit/f7de22c5b9348d9054fceddfe666f05cab850307))


## v0.40.0 (2026-10-20)

### Bug Fixes

- **realtime**: Scope events by project_id stored in .kanbus.yml
  ([`261ecbb`](https://github.com/AnthusAI/Kanbus/commit/261ecbbab8a0279702e250be6d9240c35947e666))

- **realtime**: Scope issue events by project identity on shared brokers
  ([`9d93bea`](https://github.com/AnthusAI/Kanbus/commit/9d93bea40bdeb767e7d1ec2814b3074e999b063b))

### Chores

- **kanbus**: Close Chatticus blocker stories; file hierarchy type-change follow-up
  ([`19f1afc`](https://github.com/AnthusAI/Kanbus/commit/19f1afc184c076436e7aa055139e566bf2acdf62))

- **kanbus**: File api-client type gaps and atomic close-with-comment story
  ([`74cf69b`](https://github.com/AnthusAI/Kanbus/commit/74cf69bf65347c3bf201b5c1fd2437aec9ace156))

- **kanbus**: File package compatibility table task
  ([`eb188d6`](https://github.com/AnthusAI/Kanbus/commit/eb188d65233e870f7125a5596b715f17ef6f6dea))

- **kanbus**: Start kbs-e98cfabd
  ([`ab27d95`](https://github.com/AnthusAI/Kanbus/commit/ab27d95b5c5574ad59a984ab80d58525b6e6f5eb))

### Documentation

- Regenerate CLI reference for kbs migrate project-id
  ([`54b07fc`](https://github.com/AnthusAI/Kanbus/commit/54b07fc7475368abff3e26941543e9846d894d64))

### Features

- **api-client**: Type dependencies, document server semantics, release 0.1.1
  ([`4b0713a`](https://github.com/AnthusAI/Kanbus/commit/4b0713a421ddb1a4051b923a9f4319f2bb6eee8b))


## v0.39.0 (2026-10-20)

### Bug Fixes

- **api-client**: Trim trailing slashes without a backtracking regex
  ([`4f4c77f`](https://github.com/AnthusAI/Kanbus/commit/4f4c77fd0de1242e7484071c515ea8965ad35c12))

- **cdk**: Test the construct before bundling the Lambda package; release 0.1.1
  ([`2e9d625`](https://github.com/AnthusAI/Kanbus/commit/2e9d625dc7dc880bd60066495dbcaa732da562a7))

- **console**: Anchor tenant state validation to server data root
  ([`886005f`](https://github.com/AnthusAI/Kanbus/commit/886005f79238830d12b79cd704095137ca04ab0c))

- **console**: Constrain tenant notification persistence paths
  ([`b1a9a5d`](https://github.com/AnthusAI/Kanbus/commit/b1a9a5d54f2d00b991577f9788f960412f743672))

- **console**: Isolate tenant UI state and notification channels
  ([`96e2149`](https://github.com/AnthusAI/Kanbus/commit/96e2149467498409bc4023b2db4d413c123ee29a))

- **console**: Resolve tenant state prefixes from directory entries
  ([`66dfd69`](https://github.com/AnthusAI/Kanbus/commit/66dfd69771c8fb017acbb651a1b3154a2ff86dc2))

- **console**: Resolve the task-detail-panel subpath in the type filter verifier
  ([`adad271`](https://github.com/AnthusAI/Kanbus/commit/adad271f158f665db0c9650aa173e23e03e2fb06))

- **console**: Retain the existing error debug derive
  ([`9fb0537`](https://github.com/AnthusAI/Kanbus/commit/9fb05378e521fb54b19a7b6297373eff3af6011c))

### Chores

- **kanbus**: Board archive/restore/purge design; tenant-wide view requirement
  ([`b9b0c25`](https://github.com/AnthusAI/Kanbus/commit/b9b0c25684ca9db34a849b5409a10ed7025d8e88))

- **kanbus**: CDK construct requirements from Chatticus
  ([`44dfcd3`](https://github.com/AnthusAI/Kanbus/commit/44dfcd316b0f8a300171dc1e9ee8770dc8c66b77))

- **kanbus**: Close kbs-0b5297d1 and kbs-e9e8aae7
  ([`a1fb7aa`](https://github.com/AnthusAI/Kanbus/commit/a1fb7aa30b0579cdfc3cf6c27c5e05b0410a8827))

- **kanbus**: Close kbs-344f42ca; start kbs-791a7373
  ([`d81bfae`](https://github.com/AnthusAI/Kanbus/commit/d81bfae090d9d6f22d4dbd93f1a8ed3b52c6bff9))

- **kanbus**: Close kbs-555319 and kbs-56b118 after Ryan's acceptance
  ([`590ad61`](https://github.com/AnthusAI/Kanbus/commit/590ad612e93f4009322e12ec01992d33f8f200de))

- **kanbus**: Close kbs-9cb5cb40 after PR #502
  ([`07fad45`](https://github.com/AnthusAI/Kanbus/commit/07fad45b7b31676f0060b41a7e4e570707dc7091))

- **kanbus**: Close kbs-b34ecc after PR #490
  ([`b10b9fd`](https://github.com/AnthusAI/Kanbus/commit/b10b9fd45f5333b67ae52066d23e270899bfe55b))

- **kanbus**: Close kbs-f222b6ee; start kbs-344f42ca
  ([`a4ea266`](https://github.com/AnthusAI/Kanbus/commit/a4ea2663ec1638ce6a7cf02aa0121ca080f4e96a))

- **kanbus**: Commit board state
  ([`08af9cd`](https://github.com/AnthusAI/Kanbus/commit/08af9cd634ffe4fa383db9df34b0ec5dc9a64e06))

- **kanbus**: Commit board state
  ([`4970809`](https://github.com/AnthusAI/Kanbus/commit/4970809e644905aa7ebc947f110cb784422e4ae7))

- **kanbus**: Commit board state
  ([`2320b6a`](https://github.com/AnthusAI/Kanbus/commit/2320b6a046fe56debb3e77f2ddcdd5d02de0bb00))

- **kanbus**: Commit board state
  ([`356da6d`](https://github.com/AnthusAI/Kanbus/commit/356da6de0da4bd2839ec8aa6a852c59b926ab258))

- **kanbus**: Commit board state
  ([`72bc558`](https://github.com/AnthusAI/Kanbus/commit/72bc5584ebdd7776b11da70b743acc2eadcb4d2b))

- **kanbus**: Commit board state (issues)
  ([`b99079d`](https://github.com/AnthusAI/Kanbus/commit/b99079d19b2604bb2623ac61d99d0f2750f18744))

- **kanbus**: File Chatticus cloud board epic and stories
  ([`eed896a`](https://github.com/AnthusAI/Kanbus/commit/eed896acb079d831e884c8b61ff2103309f83ffe))

- **kanbus**: File cross-project realtime leak bug
  ([`f399c3f`](https://github.com/AnthusAI/Kanbus/commit/f399c3f96207be36345d5b8d2f7c57022935989c))

- **kanbus**: File embedder data interface story from Chatticus
  ([`fa04392`](https://github.com/AnthusAI/Kanbus/commit/fa04392432c95e7f1784260b265e3787741a60f9))

- **kanbus**: File event identifier privacy bug
  ([`534ecd1`](https://github.com/AnthusAI/Kanbus/commit/534ecd1c1a5bfa43a66155a1c426f6e36a16dcca))

- **kanbus**: File flaky ai_credentials test race
  ([`fb20b69`](https://github.com/AnthusAI/Kanbus/commit/fb20b698841628522e8cb78ae108787bfd3d3d4c))

- **kanbus**: File formatIssueId hook story for Papyrus
  ([`01dfd6c`](https://github.com/AnthusAI/Kanbus/commit/01dfd6ce38cdf3c41f8457d778a822ae03c69619))

- **kanbus**: Reconcile board with merged work (close kbs-3614f8, kbs-215bc6; start kbs-b34ecc;
  comments)
  ([`cf2c77d`](https://github.com/AnthusAI/Kanbus/commit/cf2c77d7ec896211e423d6de78e945ac35d571e5))

- **kanbus**: Record Chatticus actor/default-config requirements; file board deletion story
  ([`91ec11e`](https://github.com/AnthusAI/Kanbus/commit/91ec11e1b1710afa37b29f15e1eed1b1d5e732fc))

- **kanbus**: Record offline-parsing requirement on kbs-460415fd
  ([`c71b2b3`](https://github.com/AnthusAI/Kanbus/commit/c71b2b3dbdec695b815e732333e62c68f9ff06fe))

- **kanbus**: Record per-bot board mapping decision
  ([`d41a628`](https://github.com/AnthusAI/Kanbus/commit/d41a628b7b7367ac885c82bb082ceb9c6a65c63a))

- **kanbus**: Spec kbs-9cb5cb40 per-request board scope; file board provisioning story
  ([`a362d0e`](https://github.com/AnthusAI/Kanbus/commit/a362d0e3af25c9148e6a4f6e7304319cf8b0a736))

- **kanbus**: Spec kbs-f222b6ee service principals
  ([`5c940e0`](https://github.com/AnthusAI/Kanbus/commit/5c940e0029cb4ed0ca84d7e8d9f78a0becba80d9))

### Continuous Integration

- Make Rust toolchain install deterministic
  ([`85bbc6c`](https://github.com/AnthusAI/Kanbus/commit/85bbc6cf45a4d12b1466ee57c993f3ec5bc6ee2f))

- Set up Rust from a clean toolchain via a local composite action
  ([`a838e21`](https://github.com/AnthusAI/Kanbus/commit/a838e21f5e1c907a4fca1fc7e46ac26f620ad868))

### Documentation

- **kanbus-api**: Cross-board gateway route and unchanged budgets in the migration note
  ([`7511c0c`](https://github.com/AnthusAI/Kanbus/commit/7511c0c9b4fb255a6fb41ffcffadf7e6f4881f0c))

### Features

- **api-client**: Add typed @kanbus/api-client package and release job
  ([`d9277f5`](https://github.com/AnthusAI/Kanbus/commit/d9277f5e24f244b4a91b4c26f0d1895e5b828020))

- **cdk**: Add @kanbus/cdk construct and release job
  ([`c1202ed`](https://github.com/AnthusAI/Kanbus/commit/c1202edbe982a625cec59aa3cba2cebf3035c99b))

- **cdk**: Deploy the archive sweeper on a schedule (0.2.0)
  ([`0fac2f2`](https://github.com/AnthusAI/Kanbus/commit/0fac2f29667a1d5cc90f4d08db20815fef3e38a1))

- **kanbus-api**: Archive, restore and purge a board, with a sweeper for expired archives
  ([`3741ee0`](https://github.com/AnthusAI/Kanbus/commit/3741ee0eb65858e80810800e49d936ee30922abe))

- **kanbus-api**: Authenticate trusted service callers by IAM role with delegated actor
  ([`eba0d16`](https://github.com/AnthusAI/Kanbus/commit/eba0d164721dc231d010390b5281b5c1e1e76c64))

- **kanbus-api**: Parent and dependency writes and hierarchical deletes with leased relations
  records
  ([`68bca34`](https://github.com/AnthusAI/Kanbus/commit/68bca3431448e05d410fd3c16e655408cdc10437))

- **kanbus-api**: Provision a board with PUT /{tenant}/{project}/api/config
  ([`32ca738`](https://github.com/AnthusAI/Kanbus/commit/32ca73844c31387efe11c3cb1a99127488712bd8))

- **kanbus-api**: Resolve boards from the request path with group-claim grants
  ([`2c6e8a5`](https://github.com/AnthusAI/Kanbus/commit/2c6e8a527753d61ab03180fea6a16885aa66d701))

- **ui**: Host formatIssueId hook for issue id display (0.4.1)
  ([`d3caa1b`](https://github.com/AnthusAI/Kanbus/commit/d3caa1b8b960fac7ec02847b9f73e9c87413fea8))

### Performance Improvements

- **console**: Virtualize board columns, memoize cards, lazy-load heavy panels
  ([`098f2a9`](https://github.com/AnthusAI/Kanbus/commit/098f2a9931aec50226ab0f4b10ba76f85d024f68))


## v0.38.0 (2026-10-20)

### Bug Fixes

- **console**: Escape the font host in the theme step pattern
  ([`53738f0`](https://github.com/AnthusAI/Kanbus/commit/53738f09ccbab0a1992bc69bf75ea8d49354f669))

- **console**: Repair the board theme step after the font assertion edit
  ([`0939759`](https://github.com/AnthusAI/Kanbus/commit/09397591d2e40223a34dc9720e38c86fb9c675e1))

- **ui**: Address review findings on themes docs, stored mode validation and hover contrast
  ([`ae6b6cd`](https://github.com/AnthusAI/Kanbus/commit/ae6b6cd8a1eda2709cea8bda1be98f8a5f981ef0))

- **ui**: Keep the themed priority label a tinted pill
  ([`9bcd957`](https://github.com/AnthusAI/Kanbus/commit/9bcd95719d5a8bf44ec1f8c67637295dabd52a8f))

- **ui**: Size the themed type filter in the theme UI font at 11px with an accent underline
  ([`fe9b377`](https://github.com/AnthusAI/Kanbus/commit/fe9b37716f41faa7f1d896fe87abb983b2133aee))

### Chores

- **kanbus**: Close kbs-cb34cc24 as superseded by #494
  ([`d7ed7a9`](https://github.com/AnthusAI/Kanbus/commit/d7ed7a99194d93319b1a5a6513f6f6dbdd3c4bf9))

- **kanbus**: Commit board state
  ([`da82d94`](https://github.com/AnthusAI/Kanbus/commit/da82d9444b1e3081dc3a90400913ff1544098caa))

- **kanbus**: Commit board state
  ([`af06056`](https://github.com/AnthusAI/Kanbus/commit/af0605628af914366dfde2acaf882df23952e929))

- **kanbus**: File @kanbus/ui embedder story from Chatticus
  ([`37a6616`](https://github.com/AnthusAI/Kanbus/commit/37a66160f0f75d8807149712ad6e0212543fad8e))

- **kanbus**: File audit bugs 2026-10-20 ([#498](https://github.com/AnthusAI/Kanbus/pull/498),
  [`dcb4f81`](https://github.com/AnthusAI/Kanbus/commit/dcb4f81737ae2b472710e571d2081b7078097dad))

- **kanbus**: File CI Set up Rust flake
  ([`1bf8db1`](https://github.com/AnthusAI/Kanbus/commit/1bf8db197e2e391a0eb8feddc8e163a9ef98b4aa))

- **kanbus**: File console board style story
  ([`c8d14da`](https://github.com/AnthusAI/Kanbus/commit/c8d14da2a983780c37447427479b4a5889624ead))

### Features

- **console**: Bundle theme fonts, add matching python and rust settings steps, release ui 0.4.0
  ([`a9aa089`](https://github.com/AnthusAI/Kanbus/commit/a9aa089f15bd126714ae27b97b65386e518daee4))

- **ui**: Add four editorial board themes with light and dark modes and a console theme picker
  ([`493be00`](https://github.com/AnthusAI/Kanbus/commit/493be0086e4fcf978dc45067b6fa89fa1d4a512c))


## v0.37.0 (2026-10-20)

### Bug Fixes

- **ui**: Keep the keyboard focus ring on newsprint type filter tabs
  ([`bf0c0c6`](https://github.com/AnthusAI/Kanbus/commit/bf0c0c6d72cca993e67a8127110480a567fa9bf6))

- **ui**: Restore console issue type selector styling
  ([`2729b9e`](https://github.com/AnthusAI/Kanbus/commit/2729b9ead560b7facbd4eef2718b27b04456bf4c))

### Chores

- **kanbus**: Close kbs-a1a47f23 after PR #473
  ([`083eadf`](https://github.com/AnthusAI/Kanbus/commit/083eadf7b82102c42d1283cb8d3ec7833831f1c2))

- **kanbus**: File Biblicus 0.36.0 methodology findings
  ([`3585dac`](https://github.com/AnthusAI/Kanbus/commit/3585dacfbff9e13399ddb96c88539d1d58499d1d))

- **kanbus**: File Biblicus methodology dogfood findings
  ([`0b4e647`](https://github.com/AnthusAI/Kanbus/commit/0b4e64717cf5f88398e37ce53530ba2c2748190a))

- **kanbus**: File console selector styling bug; close kbs-65914cd1 after PR #487
  ([`a648f89`](https://github.com/AnthusAI/Kanbus/commit/a648f89316719559b3163de942be3afae708133f))

- **kanbus**: File kbs commit event-file bug from Biblicus
  ([`539449b`](https://github.com/AnthusAI/Kanbus/commit/539449b8ef51dcb68ffe08f744f5e05827a6a27b))

- **kanbus**: Re-apply kbs-a0a92814 acceptance comment and close after merging develop
  ([`a1a3b78`](https://github.com/AnthusAI/Kanbus/commit/a1a3b78a767406237b585edf1b609e78f2e3c2f6))

- **kanbus**: Record 2026-10-19 acceptance audits and worker tickets
  ([`f948d69`](https://github.com/AnthusAI/Kanbus/commit/f948d6990f3ece15825ce03612cdce84a2f2f814))

- **kanbus**: Record events decision on kbs-65914cd1; mark active work in progress
  ([`3228177`](https://github.com/AnthusAI/Kanbus/commit/3228177a2322edc5e47c2a00b7976a0e0fc5823e))

- **ui**: Release @kanbus/ui 0.3.1 with the console type selector fix
  ([`d410fe1`](https://github.com/AnthusAI/Kanbus/commit/d410fe12ccf43325e81db5d6974441dd86ab67e5))

### Features

- **commit**: Commit events with issues by default; events config key turns generation off
  ([`c16c9b9`](https://github.com/AnthusAI/Kanbus/commit/c16c9b911ae1fec990dd1f2e434cbe08e789dbb7))

### Testing

- **virtual-projects**: Run scenarios against the real CLI and fix exposed gaps
  ([`203f2ae`](https://github.com/AnthusAI/Kanbus/commit/203f2ae604af159a6c18436464b3e890a188ef8e))


## v0.36.0 (2026-10-19)

### Documentation

- Grouped sidebar navigation and site styles for the Papyrus docs site
  ([`2f3246f`](https://github.com/AnthusAI/Kanbus/commit/2f3246f13b9f9236136d0ccbedbf3d044b1a2e7b))

- Keep cross-page links and add redirects from the old MkDocs URLs
  ([`2f3246f`](https://github.com/AnthusAI/Kanbus/commit/2f3246f13b9f9236136d0ccbedbf3d044b1a2e7b))

### Refactoring

- **console**: Unify realtime, bootstrap, notification and telemetry routes
  ([`b231b3e`](https://github.com/AnthusAI/Kanbus/commit/b231b3ef3a73f74945b6abd435ade99ff069a21c))


## v0.35.0 (2026-10-17)


## v0.34.0 (2026-10-16)

### Bug Fixes

- Align Virtuus issue store with canonical schema
  ([`30ad66d`](https://github.com/AnthusAI/Kanbus/commit/30ad66de1c88b6184ce03bb8e028ca07af6c04c0))

- Consume published Virtuus Python package
  ([`27f73a5`](https://github.com/AnthusAI/Kanbus/commit/27f73a512104880f44b1dd1b5364823bb3d78760))

- Generate right-now summaries lazily and report unpriced LLM cost
  ([`2fca195`](https://github.com/AnthusAI/Kanbus/commit/2fca1952e47a3d127ce9d62275153ecf2458e45a))

- Install Virtuus Python package from source subdirectory
  ([`07f95af`](https://github.com/AnthusAI/Kanbus/commit/07f95aff6d179a0a6047e7fb63385c0e65bafb24))

- Pin anthus-footer to the old footer version plus the Primus rename
  ([`6b5c854`](https://github.com/AnthusAI/Kanbus/commit/6b5c854cf4f2cc3e8e0a75b35384f4ff7661a49a))

- Redact project paths from daemon diagnostics
  ([`bb34eed`](https://github.com/AnthusAI/Kanbus/commit/bb34eed5eca8efbe8fb6c00bf29bd2ec443deeef))

- Remove stale index cache benchmark checks
  ([`f6c97c9`](https://github.com/AnthusAI/Kanbus/commit/f6c97c9f105e71b151df3c0828d2624fa387f46e))

- **cli**: Show configured statuses with no issues in list output (kbs-60bf38)
  ([#387](https://github.com/AnthusAI/Kanbus/pull/387),
  [`d6fe870`](https://github.com/AnthusAI/Kanbus/commit/d6fe8701fdf731742555f9f2b8d0263abd475649))

- **console**: Board horizontal scroll no longer jumps on realtime updates (kbs-217bf8)
  ([#375](https://github.com/AnthusAI/Kanbus/pull/375),
  [`bd2b67f`](https://github.com/AnthusAI/Kanbus/commit/bd2b67fdd4d7f35fc823f0dc26b311fef6a29ec4))

- **console**: Keep the board's horizontal scroll while cards animate (kbs-217bf8)
  ([#375](https://github.com/AnthusAI/Kanbus/pull/375),
  [`bd2b67f`](https://github.com/AnthusAI/Kanbus/commit/bd2b67fdd4d7f35fc823f0dc26b311fef6a29ec4))

- **coordination**: Initialize MQTT scenario messages
  ([`90415eb`](https://github.com/AnthusAI/Kanbus/commit/90415eba375132739958b5ec85d4f4c3f5dc91ec))

- **storage**: Treat the Virtuus daemon as an optional JIT accelerator
  ([`1f74c32`](https://github.com/AnthusAI/Kanbus/commit/1f74c32d202c76c29ab53f62ba73bf8c438f0274))

- **ui**: Preserve contextual and hierarchy selector semantics
  ([`e24aea7`](https://github.com/AnthusAI/Kanbus/commit/e24aea72290124e8596f29ae617d10b3fb63465c))

### Build System

- Pin Kanbus to merged Virtuus service
  ([`55b03eb`](https://github.com/AnthusAI/Kanbus/commit/55b03eba3d0d7ea331dafe1b719715e11ccd349b))

- Pin Kanbus to Virtuus 0.5.2
  ([`acc92be`](https://github.com/AnthusAI/Kanbus/commit/acc92bebe22a58586392df33cd82087090efdc61))

- Update Virtuus resident service revision
  ([`a382fe9`](https://github.com/AnthusAI/Kanbus/commit/a382fe96df17884be07de2e1aae7fc1bb3b3f145))

- **api**: Pin fully covered shared storage
  ([`2cb3ae3`](https://github.com/AnthusAI/Kanbus/commit/2cb3ae31dfa8a5b349b592052cbd83963113febd))

- **release**: Consume published portable storage
  ([`a1af348`](https://github.com/AnthusAI/Kanbus/commit/a1af348a2fb25e0cd9ae9168c0fd089e0d4d95e1))

### Chores

- Bump anthus-footer to the Primus-renamed footer
  ([`4970700`](https://github.com/AnthusAI/Kanbus/commit/497070073f5e6e2f74b52d0ce20cbc6739b4053e))

- Drop unused import flagged by ruff ([#387](https://github.com/AnthusAI/Kanbus/pull/387),
  [`d6fe870`](https://github.com/AnthusAI/Kanbus/commit/d6fe8701fdf731742555f9f2b8d0263abd475649))

- Rename Plexus to Primus
  ([`17868e3`](https://github.com/AnthusAI/Kanbus/commit/17868e3eeaec024bef2f67406338e17979886791))

- **kanbus**: Commit board state (issues)
  ([`9431d53`](https://github.com/AnthusAI/Kanbus/commit/9431d5346365e73d42e08846be3a3a78fc846f30))

- **kanbus**: Commit board state (issues)
  ([`7a81013`](https://github.com/AnthusAI/Kanbus/commit/7a810130fc45eb4aad4ef0ace86708d58308aaa2))

- **kanbus**: Commit board state (issues)
  ([`7456322`](https://github.com/AnthusAI/Kanbus/commit/7456322643905b3c1c9c6c722909e919d5b11998))

- **kanbus**: Commit board state (issues)
  ([`703af43`](https://github.com/AnthusAI/Kanbus/commit/703af43d859269249003f8b8559b7fbb6556e283))

- **kanbus**: Commit board state (issues)
  ([`c3e06d2`](https://github.com/AnthusAI/Kanbus/commit/c3e06d2eba3efc26da7e40a5c5c072cf93184b57))

- **kanbus**: Commit board state (issues)
  ([`be80d5b`](https://github.com/AnthusAI/Kanbus/commit/be80d5ba8b7166fc299ee6305a376629b6c586a4))

- **kanbus**: Commit board state (issues)
  ([`df868cb`](https://github.com/AnthusAI/Kanbus/commit/df868cbe0c6f30a5c480dc4aa8671b5ca1d35b46))

- **kanbus**: File usability tickets kbs-592969 de99e5 775034 99bbb7 a11be7 2d6653 3b0e25
  ([#397](https://github.com/AnthusAI/Kanbus/pull/397),
  [`02c1cef`](https://github.com/AnthusAI/Kanbus/commit/02c1cef08485daa5117a14d02e92019a3812290d))

- **kanbus**: Record shared board parity verification
  ([`454f165`](https://github.com/AnthusAI/Kanbus/commit/454f165b8fffa1f2b07c0795faf0f5666a63cbf5))

- **lint**: Satisfy rust 1.88 clippy across step files and tests
  ([`e7cdf9f`](https://github.com/AnthusAI/Kanbus/commit/e7cdf9f3474635c336c5a97fe3ce1f5b805c1558))

### Documentation

- **kbs-60bf38**: Record CI blocker status on the issue
  ([#387](https://github.com/AnthusAI/Kanbus/pull/387),
  [`d6fe870`](https://github.com/AnthusAI/Kanbus/commit/d6fe8701fdf731742555f9f2b8d0263abd475649))

### Features

- Back Kanbus issue storage with Virtuus
  ([`0ff8d76`](https://github.com/AnthusAI/Kanbus/commit/0ff8d765a16609dbbfd9dfb6b01873ce252c2591))

- Index Kanbus labels and blocked dependencies in Virtuus
  ([`bea3f42`](https://github.com/AnthusAI/Kanbus/commit/bea3f42655825f7cd2276da04361af36db01056b))

- Route issue deletes through Virtuus service
  ([`8ebabbe`](https://github.com/AnthusAI/Kanbus/commit/8ebabbe3439d6055a2887fe1689dee813550d7f3))

- Route issue storage through Virtuus service
  ([`7d13e2e`](https://github.com/AnthusAI/Kanbus/commit/7d13e2e6518883f527b8d1ac9625da4d3ae50076))

- **console**: Show agent message and run metadata in conversation events (kbs-15ffe1)
  ([#376](https://github.com/AnthusAI/Kanbus/pull/376),
  [`0d898ca`](https://github.com/AnthusAI/Kanbus/commit/0d898cac3591808e7a5f4a8d99c7f730f1f1e044))

- **ui**: Share complete board interactions across console and hosts
  ([`eb781a1`](https://github.com/AnthusAI/Kanbus/commit/eb781a1626ad01861b71438ea6eda317d1ab7fd6))

### Refactoring

- Remove legacy Kanbus issue index cache
  ([`f63e855`](https://github.com/AnthusAI/Kanbus/commit/f63e85565549f9a0986994df2837fa0b75aa3b7e))

- Route issue listing through Virtuus
  ([`43110c1`](https://github.com/AnthusAI/Kanbus/commit/43110c1b925fc79bd54f8e15192814cbb63043c0))

- Route issue relocation through Virtuus
  ([`4f75d0f`](https://github.com/AnthusAI/Kanbus/commit/4f75d0fe9083ea9e22261b6ee753e497cb62c3af))

- Use resident table for issue identifiers
  ([`958f968`](https://github.com/AnthusAI/Kanbus/commit/958f9682e03fa457ecb6963702e6ba18332bbc0c))

### Testing

- Benchmark Virtuus resident issue storage
  ([`1a2bfff`](https://github.com/AnthusAI/Kanbus/commit/1a2bfff92b2e89950124290af125c795004f08ad))

- Cover resident Virtuus issue storage
  ([`81848b8`](https://github.com/AnthusAI/Kanbus/commit/81848b8f1651f3c4040821f4241a50a96a28f109))

- Isolate coordination broker from unrelated publications
  ([`41af6a5`](https://github.com/AnthusAI/Kanbus/commit/41af6a50d7f4ebbaf4086ba2b4c0f06d77bb3535))

- Remove legacy cache index scenarios
  ([`2b2ad3e`](https://github.com/AnthusAI/Kanbus/commit/2b2ad3e8a43a13bb9ae024f427abafb917b18937))

- Replace legacy cache coverage with Virtuus store
  ([`382f159`](https://github.com/AnthusAI/Kanbus/commit/382f159c52e29326dd04c4b0551d6f89445ff0ab))

- **console**: Wait for the board card, not the hidden status tree title
  ([#375](https://github.com/AnthusAI/Kanbus/pull/375),
  [`bd2b67f`](https://github.com/AnthusAI/Kanbus/commit/bd2b67fdd4d7f35fc823f0dc26b311fef6a29ec4))

- **coverage**: Cover daemon fallback edge paths to hold the ratchet
  ([`bbcb638`](https://github.com/AnthusAI/Kanbus/commit/bbcb638cdc942bff52345664c40bf89260c4f9fd))

- **right-now**: Avoid writing credential literals
  ([`66ee516`](https://github.com/AnthusAI/Kanbus/commit/66ee516697383595d03180dde4d843ddce1473eb))

- **router**: Remove lease renewal race in second-clone renewal test
  ([`d7c69a9`](https://github.com/AnthusAI/Kanbus/commit/d7c69a9fe9f8af9e19bef4f498f2b591fa8360e0))

- **specs**: Restore non-issue file steps and drop legacy index feature
  ([`472cfb3`](https://github.com/AnthusAI/Kanbus/commit/472cfb3375c745099359f8eef0016e85f1313fc0))


## v0.33.0 (2026-09-26)

### Bug Fixes

- **gossip**: Run MQTT publish on a dedicated thread and isolate test HOME
  ([`79a038e`](https://github.com/AnthusAI/Kanbus/commit/79a038efce85f5c1f8e816f7bafcc2de602b26ed))

- **harness**: Make the hard-race, soft-duplicate and expiry-takeover scenarios pass live
  ([`5c5c11e`](https://github.com/AnthusAI/Kanbus/commit/5c5c11e5a15242183b53c07cc9da725d73c1ac7a))

### Chores

- **kanbus**: Commit board state (issues)
  ([`c12cad7`](https://github.com/AnthusAI/Kanbus/commit/c12cad72c6d9c87a09ddc1039567849cf3ce143c))

- **kanbus**: Commit board state (issues)
  ([`d929eb5`](https://github.com/AnthusAI/Kanbus/commit/d929eb535315e8be88a9b543f38f0f9365782578))

- **kanbus**: Commit board state (issues)
  ([`3b440b7`](https://github.com/AnthusAI/Kanbus/commit/3b440b76c750833330bde37f2e62660ed481254e))

- **kanbus**: Commit board state (issues)
  ([`5b28d87`](https://github.com/AnthusAI/Kanbus/commit/5b28d876ce25ceecbea6b9fe183a407f29ed8283))

### Documentation

- **coordination**: State tie-break, TTL garbage collection and Level 2 ownership in Gherkin prose
  ([`5002988`](https://github.com/AnthusAI/Kanbus/commit/50029880820a7796fdb3ea5d8dcb88540684150d))

### Features

- **console**: Add a write API to change or clear an issue's routing assignment (kbs-daf353)
  ([#372](https://github.com/AnthusAI/Kanbus/pull/372),
  [`ed77d41`](https://github.com/AnthusAI/Kanbus/commit/ed77d41e686a055747b10e93e75c86bb807664ed))

- **console**: Edit routing assignment from the issue detail view
  ([#373](https://github.com/AnthusAI/Kanbus/pull/373),
  [`84dce29`](https://github.com/AnthusAI/Kanbus/commit/84dce29b2d565c3de23c308f170d33db0cbb2843))

- **console**: Edit routing assignment from the issue detail view (kbs-daf353)
  ([#373](https://github.com/AnthusAI/Kanbus/pull/373),
  [`84dce29`](https://github.com/AnthusAI/Kanbus/commit/84dce29b2d565c3de23c308f170d33db0cbb2843))

- **console**: Resolve the effective agent assignment in the console snapshot (kbs-fa8c60)
  ([`9786d35`](https://github.com/AnthusAI/Kanbus/commit/9786d358d4de4fa433beba77698928fe7808654c))

- **kbs-a1201b**: Make kbs rekey pass CI in both runtimes
  ([`bff4a4c`](https://github.com/AnthusAI/Kanbus/commit/bff4a4c89736492c2b1913681fa42f7e64814b3a))

- **router**: Status-level router markers replace router.workflow (kbs-64d9b4)
  ([`7add8dc`](https://github.com/AnthusAI/Kanbus/commit/7add8dc387d318cab03a62975253fd6ce13ea9de))

### Performance Improvements

- **router**: Parse each coordination event file once per process
  ([`e5140c6`](https://github.com/AnthusAI/Kanbus/commit/e5140c6c0204d0a7dcb0f2c7552551cd68c0dc36))

### Testing

- **console**: Add Python steps and neutral assertion for the assignment editor feature
  ([#373](https://github.com/AnthusAI/Kanbus/pull/373),
  [`84dce29`](https://github.com/AnthusAI/Kanbus/commit/84dce29b2d565c3de23c308f170d33db0cbb2843))

- **console**: Move the snapshot assignment spec out of the UI runner's path
  ([`7fc63d3`](https://github.com/AnthusAI/Kanbus/commit/7fc63d3ac4c57dbbb5851bd39c1fed3ea073c982))

- **coordination**: Keep MQTT coordination scenarios independent of host brokers
  ([`44cc2ba`](https://github.com/AnthusAI/Kanbus/commit/44cc2bae91488db9cc3fb4f8f7b402599fa3357d))

- **router**: Specify launch failure behavior for both runtimes
  ([`c511b8e`](https://github.com/AnthusAI/Kanbus/commit/c511b8e810aee7df9efef4becb314574f1a9b735))

- **router**: Specify state-native router lifecycle as shared Gherkin (kbs-b8f9e1)
  ([`aa7785d`](https://github.com/AnthusAI/Kanbus/commit/aa7785d0731293b37302a3dc769e829fe62e3ebc))


## v0.32.0 (2026-09-23)

### Bug Fixes

- **harness**: Commit worker config; use the top-level coordination key
  ([`f1dcf62`](https://github.com/AnthusAI/Kanbus/commit/f1dcf62268aa2c3ad550f450853c8452002f686b))

- **harness**: Fake codex accepts a prompt that repeats the package id
  ([`e2a5bce`](https://github.com/AnthusAI/Kanbus/commit/e2a5bce4d2135d186a98f61b5fd4a95cec517a47))

- **harness**: Run workers from an in-container copy of the checkout
  ([`ad07015`](https://github.com/AnthusAI/Kanbus/commit/ad0701574bc26a87b3d09eb251817560eb6b92ab))

- **release**: Allow dirty tree for crate packaging and depend on anthus-markus from PyPI
  ([`22c7a92`](https://github.com/AnthusAI/Kanbus/commit/22c7a9241fbe8416ad9ef3839e94bcf6a3425d76))

- **router**: Let the Rust one-shot run complete packages without a forge
  ([`da80ea4`](https://github.com/AnthusAI/Kanbus/commit/da80ea4edfda2df7cff5cfcf680788fe886f2fc8))

### Chores

- **kanbus**: Commit board state (issues)
  ([`10d0218`](https://github.com/AnthusAI/Kanbus/commit/10d0218e8d07b48ca0b6639ba1bab207b89d6c4b))

- **kanbus**: Commit board state (issues)
  ([`8c657b4`](https://github.com/AnthusAI/Kanbus/commit/8c657b44105ea879590fc1768d1cf9bca039e77c))

- **kanbus**: Commit board state (issues)
  ([`5ca5070`](https://github.com/AnthusAI/Kanbus/commit/5ca50706eef3b304fb687f539096d03b6c1ca759))

- **kanbus**: Commit board state (issues)
  ([`b391f89`](https://github.com/AnthusAI/Kanbus/commit/b391f8987c005d0177a47c32aa1a706caf53aef9))

- **kanbus**: Commit board state (issues)
  ([`fdf5142`](https://github.com/AnthusAI/Kanbus/commit/fdf514296c8a450ad6bec59312295f75c790a32a))

- **kanbus**: Commit board state (issues)
  ([`4127a21`](https://github.com/AnthusAI/Kanbus/commit/4127a214e830247ae76f82dc19eb858e4be1724b))

- **kanbus**: Commit board state (issues)
  ([`33f6313`](https://github.com/AnthusAI/Kanbus/commit/33f63136b584a6a1246c417122cf88c1c9fa5746))

- **kanbus**: Commit board state (issues)
  ([`50c5a7f`](https://github.com/AnthusAI/Kanbus/commit/50c5a7f6e72d333ef7e559b992ba74fc00fe365b))

- **kanbus**: Commit board state (issues)
  ([`0a7c04e`](https://github.com/AnthusAI/Kanbus/commit/0a7c04e6c85469f4d21388349d78feff1e794c97))

- **kanbus**: Commit board state (issues)
  ([`c9579a8`](https://github.com/AnthusAI/Kanbus/commit/c9579a85735b1eb8ee2f73f2ce43d4986aa7c756))

- **kanbus**: Commit board state (issues)
  ([`b44db30`](https://github.com/AnthusAI/Kanbus/commit/b44db303248fffa37ed7805a33e841fa4f763749))

- **kanbus**: Commit board state (issues)
  ([`dc17307`](https://github.com/AnthusAI/Kanbus/commit/dc1730725898d066501ad88a5f03fd227eb39cf6))

- **kanbus**: Commit board state (issues)
  ([`4865fc9`](https://github.com/AnthusAI/Kanbus/commit/4865fc9c0b9ef4f54465fbe280281d5e84c7811d))

- **kanbus**: Commit board state (issues)
  ([`a42ca24`](https://github.com/AnthusAI/Kanbus/commit/a42ca24538b3e458d58f47132826bbbd1f4927e0))

- **kanbus**: Commit board state (issues)
  ([`5e09377`](https://github.com/AnthusAI/Kanbus/commit/5e09377e71d51ce554f4ea94ee57afbf28ca95f2))

- **kanbus**: Commit board state (issues)
  ([`fa1c7ec`](https://github.com/AnthusAI/Kanbus/commit/fa1c7ec92083a895f9862eb306a18967f8a58a2a))

- **kanbus**: Commit board state (issues)
  ([`0640d3f`](https://github.com/AnthusAI/Kanbus/commit/0640d3f1ed45c00c8f90d9e8f0d6e958862df05c))

- **kanbus**: Commit board state (issues)
  ([`d6f6a17`](https://github.com/AnthusAI/Kanbus/commit/d6f6a17cfb8022c1cd177da3bc18402adde27517))

- **kanbus**: Commit board state (issues)
  ([`61f145b`](https://github.com/AnthusAI/Kanbus/commit/61f145b1a2e712327fa4b9057e3d84cf40f072d1))

- **kanbus**: Commit board state (issues)
  ([`28c6b83`](https://github.com/AnthusAI/Kanbus/commit/28c6b83a8c3c1fbe2a10608eaaa834c142fc0be4))

### Features

- **harness**: Add --fake-agent mode to the router container harness
  ([`b3e737d`](https://github.com/AnthusAI/Kanbus/commit/b3e737d83df217cb1fc9c83a5cc7acc869e49f1c))

- **harness**: Add soft-duplicate and expiry-takeover scenarios
  ([`f1833b5`](https://github.com/AnthusAI/Kanbus/commit/f1833b5ed2e275b77ed06bae888dff818cbf6b0c))


## v0.31.0 (2026-09-23)

### Chores

- **kanbus**: Commit board state (issues)
  ([`23e208a`](https://github.com/AnthusAI/Kanbus/commit/23e208a2a025f3b9b234bf8f41d30229cd81d9e0))

### Features

- **cli**: Add setup ai and setup env for machine-wide configuration
  ([`9760857`](https://github.com/AnthusAI/Kanbus/commit/976085796607c87c893688e404a4be159bc28d6d))

### Testing

- **rust**: Make mutex api fallback test hermetic against a local broker
  ([`41b6ba5`](https://github.com/AnthusAI/Kanbus/commit/41b6ba53c511ac8561858945c06aebbe2b1f6a45))


## v0.30.0 (2026-09-23)

### Bug Fixes

- **security**: Harden daemon respawn and LiteLLM transport; exclude test fixture from CodeQL
  ([`3681b69`](https://github.com/AnthusAI/Kanbus/commit/3681b69866305942ad5cb053871bdb3d6be73386))

- **test**: Serialize console_backend tests that mutate KANBUS_TEST_AI_MOCK
  ([`ff91f4f`](https://github.com/AnthusAI/Kanbus/commit/ff91f4f47fba3daa347e1bb6070d3607a109e535))


## v0.29.0 (2026-09-18)

### Features

- **site**: Add Kanbus pricing options
  ([`ace9547`](https://github.com/AnthusAI/Kanbus/commit/ace9547a211a519a1248b22a82cb13540e699762))


## v0.28.1 (2026-09-18)

### Bug Fixes

- **site**: Include all features in footer
  ([`38692b6`](https://github.com/AnthusAI/Kanbus/commit/38692b6a6a40ccd3d255a02f2c9418d7e1c9df59))

- **site**: List Issue Router last
  ([`c29cdae`](https://github.com/AnthusAI/Kanbus/commit/c29cdaee313f784ff938918be785117a4d22f5bb))

### Refactoring

- **site**: Reuse Issue Router pictogram in hero
  ([`1849082`](https://github.com/AnthusAI/Kanbus/commit/1849082008733ed01913ea902cc0be73088d6078))


## v0.28.0 (2026-09-18)

### Bug Fixes

- **site**: Add Issue Router feature pictogram
  ([`0b363fe`](https://github.com/AnthusAI/Kanbus/commit/0b363fe4da258eea536a2aad480145ecd11bbad1))

### Chores

- **site**: Add Issue Router page metadata
  ([`e7b305d`](https://github.com/AnthusAI/Kanbus/commit/e7b305d64dcc10e44335113841965c8a2608848e))

### Features

- **site**: Add Issue Router launch page
  ([`65f5493`](https://github.com/AnthusAI/Kanbus/commit/65f549376ed6a7c42e36e61e0c73f51282af7107))


## v0.27.0 (2026-09-10)

### Bug Fixes

- **ci**: Define console board visibility step and mock Now in unit tests
  ([`da69fe1`](https://github.com/AnthusAI/Kanbus/commit/da69fe162742e80c7dfd4a6bdd9b1753e56827aa))

- **ci**: Now association trees, overlay persist, and /api/now rate limit
  ([`fb76544`](https://github.com/AnthusAI/Kanbus/commit/fb765442d48c2f7ffbb2bcd808794144fa0b8ef6))

- **ci**: Pass black, clippy, and console now Gherkin
  ([`930c412`](https://github.com/AnthusAI/Kanbus/commit/930c4127b68a7e3a2ea62208f0495c73110166a1))

- **ci**: Resolve board name in snapshot and fix console UI test steps
  ([`0560c80`](https://github.com/AnthusAI/Kanbus/commit/0560c80a14fc66ff51fab4d541cf6391d62cad8c))

- **console**: Align Now tree rows with board IssueCard layout
  ([`d56f4a5`](https://github.com/AnthusAI/Kanbus/commit/d56f4a515282d150f4d3c927b32edee7ec900545))

- **console**: Apply board IssueCard colors to Now tree rows
  ([`7adb946`](https://github.com/AnthusAI/Kanbus/commit/7adb9464f143f8258d108bd3d0e20e168821ea83))

- **console**: Apply board priority colors to Now tree priority chips
  ([`d594a2f`](https://github.com/AnthusAI/Kanbus/commit/d594a2fe85924af95fbb6dc45c93b11338874377))

- **console**: Drop expand toggle spacer on Now tree leaf rows
  ([`71ff131`](https://github.com/AnthusAI/Kanbus/commit/71ff1310c826763862e4e7195a5f30ccb83e0ca3))

- **console**: Emphasize right-now summary over title on Now tree
  ([`714d827`](https://github.com/AnthusAI/Kanbus/commit/714d8270218c902f0c03404aea7588264978d4cc))

- **console**: Move Now tree title into accent bar beside issue key
  ([`ad537a5`](https://github.com/AnthusAI/Kanbus/commit/ad537a5aaa4ceb1cf9023c67b3fccddd95a3a1ea))

- **console**: Now tab first with tree default (e1452d)
  ([`ae343ad`](https://github.com/AnthusAI/Kanbus/commit/ae343ad4b43362615da70216e46017046ac78d8a))

- **console**: Now tree title visibility, ID width, and full-row indent
  ([`b824a92`](https://github.com/AnthusAI/Kanbus/commit/b824a923dbeb7d45e1c05ba5a4aaaae66d89ff12))

- **console**: Redesign Now tree row for readable title, ID, and indent
  ([`4e6e7de`](https://github.com/AnthusAI/Kanbus/commit/4e6e7de9e390b0850b6d3280b5bd707af337e084))

- **console**: Soften Now tree summary typography slightly
  ([`f0bcba1`](https://github.com/AnthusAI/Kanbus/commit/f0bcba12535700d2675cd912b91257fbbe9742e8))

- **console**: Widen Now tree left accent rail with icon and ID
  ([`20cc521`](https://github.com/AnthusAI/Kanbus/commit/20cc52199369153ca6f6187c8abc3452e5c3ffaf))

- **console-ui**: Remove duplicate status filter step and wait for SSE refresh
  ([`4029a38`](https://github.com/AnthusAI/Kanbus/commit/4029a3860a2d362f5ddb4663ecf528e910f7b656))

- **now**: Backfill summaries for active trees
  ([`23fe04c`](https://github.com/AnthusAI/Kanbus/commit/23fe04c6692825213f7a1bc64236fb43cc7b6b1f))

- **wiki**: Defer path resolve for human render; rustfmt
  ([#205](https://github.com/AnthusAI/Kanbus/pull/205),
  [`554f235`](https://github.com/AnthusAI/Kanbus/commit/554f2352309a66f6899ccf0e7a58141984e1910e))

- **wiki**: Reuse shared valid-JSON step from right_now_cli_steps
  ([#205](https://github.com/AnthusAI/Kanbus/pull/205),
  [`554f235`](https://github.com/AnthusAI/Kanbus/commit/554f2352309a66f6899ccf0e7a58141984e1910e))

### Chores

- **kanbus**: Authorize e1452d Now-tab implementation
  ([`b7ab15f`](https://github.com/AnthusAI/Kanbus/commit/b7ab15fb36e8dec6946ea43df3ae4ac2a7791e81))

- **kanbus**: Close 56f23f; console-ui CI leftover already fixed
  ([`67246c5`](https://github.com/AnthusAI/Kanbus/commit/67246c5b6e6c20278d33427448058ae8105c85d0))

- **kanbus**: Close 87b6ce after live GitHub sync proof
  ([`0a6d956`](https://github.com/AnthusAI/Kanbus/commit/0a6d956b6b918008f72eaf684fa681b3f9b4c6dd))

- **kanbus**: Close c445a6 and fbaf62 after wiki JSON flags
  ([`c8075fa`](https://github.com/AnthusAI/Kanbus/commit/c8075fa67091bb25e46e3e485b2ac5d8c823ab46))

- **kanbus**: Commit board state (issues)
  ([`3f7e8dd`](https://github.com/AnthusAI/Kanbus/commit/3f7e8ddde00a45d0b8cb9ecb3a027faf901b5743))

- **kanbus**: Park 87b6ce on live hook proof; start 56f23f plan
  ([`903b9cb`](https://github.com/AnthusAI/Kanbus/commit/903b9cb7e6fcf7ab3170e67c7d877a1ee68d905c))

- **kanbus**: Track e1452d Now-tab card and start isolated plan
  ([`2190fbd`](https://github.com/AnthusAI/Kanbus/commit/2190fbdf5b8715f54e0af8a3a816fcfca00f652b))

### Continuous Integration

- Install rustc only for the performance job
  ([`6feefab`](https://github.com/AnthusAI/Kanbus/commit/6feefabf75ad56606f693398da0aee3cd6c7c1a9))

### Documentation

- Add agent provenance setup guide and kanb.us page
  ([`2147c34`](https://github.com/AnthusAI/Kanbus/commit/2147c3466ad648b3da0d95bd16ceb8b2d6799421))

- Simplify agent provenance naming guidance for coding agents
  ([`fe148b2`](https://github.com/AnthusAI/Kanbus/commit/fe148b2159c5eff9093f4a12e62fe3feed3c65f1))

### Features

- **agent**: Complete provenance docs and remaining CLI gaps
  ([`eb40af7`](https://github.com/AnthusAI/Kanbus/commit/eb40af73bbad574adfb295c55013b88c39256986))

- **cli**: Warn on missing agent provenance with a one-step fix
  ([`faf6481`](https://github.com/AnthusAI/Kanbus/commit/faf6481ff13615946160031f4eaac5b76cb13bce))

- **console**: Include ancestor chain in Now status-filtered tree
  ([`fd4ae4b`](https://github.com/AnthusAI/Kanbus/commit/fd4ae4be3d2536ffec7864ff12a8593b2bcbcaff))

- **console**: Now panel polish, status filter, and board name
  ([`dd919fd`](https://github.com/AnthusAI/Kanbus/commit/dd919fd8c274714fff3cb95c3454d1cedc2e5637))

- **right-now**: Backfill summaries when viewing Now
  ([`07017fe`](https://github.com/AnthusAI/Kanbus/commit/07017fe24ee3aeaeb7345fd494b514d31743bbb4))

- **wiki**: --json and --limit for list, search, render
  ([#205](https://github.com/AnthusAI/Kanbus/pull/205),
  [`554f235`](https://github.com/AnthusAI/Kanbus/commit/554f2352309a66f6899ccf0e7a58141984e1910e))

- **wiki**: Add --json and --limit flags for list and search
  ([#205](https://github.com/AnthusAI/Kanbus/pull/205),
  [`554f235`](https://github.com/AnthusAI/Kanbus/commit/554f2352309a66f6899ccf0e7a58141984e1910e))

### Testing

- Cover comment-update CLI errors and remaining Now helpers
  ([`1f93e25`](https://github.com/AnthusAI/Kanbus/commit/1f93e256401f90c23625a21477dc90d6a4c5995e))

- Cover remaining Python lines for coverage ratchet
  ([`4e7664b`](https://github.com/AnthusAI/Kanbus/commit/4e7664b8afe685b8bf602fa30b4113e1c8ded70a))

- **agent**: Specify Title Case CLI and shipped Way procedure
  ([`10066a9`](https://github.com/AnthusAI/Kanbus/commit/10066a9f38bd113e917dbe807e008c9d1267dc1e))

- **now**: Cover console Now backfill and association-tree edges
  ([`103112a`](https://github.com/AnthusAI/Kanbus/commit/103112a3b293f30ba9fd5debe4135f059b086cbe))


## v0.26.0 (2026-09-02)

### Bug Fixes

- **ci**: Deduplicate AI provider configuration cucumber steps
  ([`094fdf0`](https://github.com/AnthusAI/Kanbus/commit/094fdf0682eddfece8020e3babfde84abafbc546))

- **ci**: Repair main after develop merge
  ([`0d17b67`](https://github.com/AnthusAI/Kanbus/commit/0d17b671c1a9f6b54e4a5c64abdb6643103f68fd))

- **ci**: Resolve develop merge test collisions
  ([`4d00d1a`](https://github.com/AnthusAI/Kanbus/commit/4d00d1aa224f24258bc44ecefe53235d2448d1ba))

- **ci**: Restore issue_update test and dedupe behave mock AI step
  ([#208](https://github.com/AnthusAI/Kanbus/pull/208),
  [`b7eb2a3`](https://github.com/AnthusAI/Kanbus/commit/b7eb2a36b9d71f47f1d5d58d7ec2eb9d97ce3f87))

- **cli**: Pass list_all in direct list_command step
  ([#200](https://github.com/AnthusAI/Kanbus/pull/200),
  [`9d76766`](https://github.com/AnthusAI/Kanbus/commit/9d7676672c867816e95af77259afdb35e6f6efb0))

- **cloud**: Scope GitHub webhook tenant from URL path
  ([#202](https://github.com/AnthusAI/Kanbus/pull/202),
  [`0f52da4`](https://github.com/AnthusAI/Kanbus/commit/0f52da4496834dc465f8f0f484fafb57f23f938d))

- **console**: Isolate agent metadata comment scenarios from timestamps
  ([#203](https://github.com/AnthusAI/Kanbus/pull/203),
  [`bae4ed6`](https://github.com/AnthusAI/Kanbus/commit/bae4ed6363bb272bf74a978cda9926fcfe2fda03))

### Chores

- Refresh coverage baselines after main merge
  ([`cc1a5fb`](https://github.com/AnthusAI/Kanbus/commit/cc1a5fb630f91bda2b804b559628dd5f49dd7e47))

- Update coverage baselines for CI fix branch metrics
  ([`4fd539a`](https://github.com/AnthusAI/Kanbus/commit/4fd539a74d8336625b434d29f15cb698c369f7f1))

- **kanbus**: Accept 17b4a4 agent-docs plan
  ([`a4b32e4`](https://github.com/AnthusAI/Kanbus/commit/a4b32e4d2ea4d3cf76f63ad50af1f9371ce1cd1b))

- **kanbus**: Close 17b4a4 and 5dd18e after #204
  ([`6f9d77c`](https://github.com/AnthusAI/Kanbus/commit/6f9d77cb4bb6a78b88cd7cc6470075fb20640f79))

- **kanbus**: Close 3b5cc3 NAT-free S3-bridge sync after #201
  ([`218bfbe`](https://github.com/AnthusAI/Kanbus/commit/218bfbe82606fa7713b7e04c44db1bcab8affd08))

- **kanbus**: Close 6d42b9 AgentMetadataBlock; authorize dd1f4a Gherkin
  ([`468d5b8`](https://github.com/AnthusAI/Kanbus/commit/468d5b87f21f2d6cefaa30fccd2d05da6d0084ca))

- **kanbus**: Close d4b205 CLI rough-edges after #200
  ([`afa8deb`](https://github.com/AnthusAI/Kanbus/commit/afa8debdc7c3e890acd60643df59b69c8068ebcc))

- **kanbus**: Close dd1f4a console agent Gherkin after #203
  ([`67b6021`](https://github.com/AnthusAI/Kanbus/commit/67b60214d35d0a275241b990a9e509200e72adab))

- **kanbus**: Close shipped agent-metadata CLI cards; start console spec
  ([`b70c93a`](https://github.com/AnthusAI/Kanbus/commit/b70c93aafae1231760900b49f23b228d4cfff58a))

- **kanbus**: Commit board state (issues)
  ([`0930d59`](https://github.com/AnthusAI/Kanbus/commit/0930d59bec9388da0ee5741cb614edf65f37253a))

- **kanbus**: Commit board state (issues)
  ([`64bd24e`](https://github.com/AnthusAI/Kanbus/commit/64bd24e5728abd21853058cf3c8b257039e19a80))

- **kanbus**: Commit board state for CLI rough-edges epic
  ([`bad253e`](https://github.com/AnthusAI/Kanbus/commit/bad253e63408fdcb88396ba83939a3713d843c3d))

- **kanbus**: Correct c445a6 wiki-flags plan
  ([`8e654b4`](https://github.com/AnthusAI/Kanbus/commit/8e654b4871553b0566624970790dcfc5c547ccbe))

- **kanbus**: File NAT idle-cost bug on the cloud foundation
  ([#198](https://github.com/AnthusAI/Kanbus/pull/198),
  [`34ebc3f`](https://github.com/AnthusAI/Kanbus/commit/34ebc3f5c3d72c9670437af25a4450d12069f74e))

- **kanbus**: Hold 3b5cc3 on isolated IoT publish path
  ([`eb8a73c`](https://github.com/AnthusAI/Kanbus/commit/eb8a73c913373bc39792606ecfc2b63b84c69b25))

- **kanbus**: Note #203 CI reject on dd1f4a console Gherkin
  ([`790fe45`](https://github.com/AnthusAI/Kanbus/commit/790fe4534073d1d5cc84934a28418ef948072f4b))

- **kanbus**: Note d4b205 acceptance approve
  ([`ead27fa`](https://github.com/AnthusAI/Kanbus/commit/ead27faefc879a500b16377a86534129e3d16eb0))

- **kanbus**: Note d4b205 plan accepted
  ([`5039848`](https://github.com/AnthusAI/Kanbus/commit/503984854dab44581fe1e3047790c5cc12d8a9e9))

- **kanbus**: Note dd1f4a PR 203 awaiting CI and acceptance
  ([`2601321`](https://github.com/AnthusAI/Kanbus/commit/260132188a1964fa783d00f9d197960f183d1c8d))

- **kanbus**: Note PR 200 coverage-ratchet send-back
  ([`caa0092`](https://github.com/AnthusAI/Kanbus/commit/caa009206fe14d57a69f51f4f5112c2b5dfd2b4b))

- **kanbus**: Remove orphaned issue files ([#200](https://github.com/AnthusAI/Kanbus/pull/200),
  [`9d76766`](https://github.com/AnthusAI/Kanbus/commit/9d7676672c867816e95af77259afdb35e6f6efb0))

- **kanbus**: Start 17b4a4 and c445a6 planning
  ([`a34bf2e`](https://github.com/AnthusAI/Kanbus/commit/a34bf2efcd3e19bcc5d69934d6e2131528db494a))

### Documentation

- Document agent metadata flags and env vars ([#204](https://github.com/AnthusAI/Kanbus/pull/204),
  [`c132d14`](https://github.com/AnthusAI/Kanbus/commit/c132d1433f20886359969f16e3101fdcc3bd4565))

### Features

- **cli**: Add just-in-time right-now summaries and kbs now
  ([`2ad9d97`](https://github.com/AnthusAI/Kanbus/commit/2ad9d97ce0a1416da35422a1b1cc3472bcd93654))

- **cli**: Idempotent updates, kbs commit, list --all, dep help
  ([#200](https://github.com/AnthusAI/Kanbus/pull/200),
  [`9d76766`](https://github.com/AnthusAI/Kanbus/commit/9d7676672c867816e95af77259afdb35e6f6efb0))

- **console**: Add agent metadata Gherkin and step coverage
  ([#203](https://github.com/AnthusAI/Kanbus/pull/203),
  [`bae4ed6`](https://github.com/AnthusAI/Kanbus/commit/bae4ed6363bb272bf74a978cda9926fcfe2fda03))

### Testing

- **cli**: Cover new CLI paths for coverage ratchet
  ([#200](https://github.com/AnthusAI/Kanbus/pull/200),
  [`9d76766`](https://github.com/AnthusAI/Kanbus/commit/9d7676672c867816e95af77259afdb35e6f6efb0))


## v0.25.0 (2026-09-02)

### Bug Fixes

- **cli**: Remove default 50-issue cap from list (parity with Rust)
  ([`deedcef`](https://github.com/AnthusAI/Kanbus/commit/deedcef8f96b5f7e28b991602457a29b918ed29e))

- **cli**: Satisfy rustfmt on wiki after develop merge
  ([`deedcef`](https://github.com/AnthusAI/Kanbus/commit/deedcef8f96b5f7e28b991602457a29b918ed29e))

### Chores

- **kanbus**: Close screenshot epic children shipped in 0.24.1
  ([`efd704a`](https://github.com/AnthusAI/Kanbus/commit/efd704a9553e8393cf3f489fee2adaaaf4515c5f))


## v0.24.1 (2026-08-31)

### Bug Fixes

- **ci**: Include screenshot testdata in crate and align beads-interop toolchain
  ([`2a12b14`](https://github.com/AnthusAI/Kanbus/commit/2a12b14e3125262803a77d7479856b6a6fd3c3c4))


## v0.24.0 (2026-08-31)

### Bug Fixes

- **ci**: Black-format screenshot step definitions
  ([`d81b1a4`](https://github.com/AnthusAI/Kanbus/commit/d81b1a40e4efae15d4692910b2943b8c28282898))

- **ci**: Exercise screenshot paths during llvm-cov helper run
  ([`42237f4`](https://github.com/AnthusAI/Kanbus/commit/42237f40242e52db2f6b61a3e0bef5fe98615025))

- **ci**: Restore embedded-assets coverage without running live screenshot
  ([`f139566`](https://github.com/AnthusAI/Kanbus/commit/f13956623d269bb5d2c82cce7bb006c72c4076bb))

- **ci**: Run cucumber CLI inline under coverage instrumentation
  ([`28ca660`](https://github.com/AnthusAI/Kanbus/commit/28ca660401e926f8b70b3cf3f594d6ba3850feea))

- **ci**: Run screenshot coverage helper as a standalone test
  ([`ad0dc3c`](https://github.com/AnthusAI/Kanbus/commit/ad0dc3c551716c58501ccfabb33f3fc0eed251ac))

- **ci**: Rustfmt node-missing screenshot step
  ([`37c765b`](https://github.com/AnthusAI/Kanbus/commit/37c765bac0ddf345ded27d5ecf26c7628c9c3796))

- **ci**: Rustfmt screenshot step definitions
  ([`9e1e57e`](https://github.com/AnthusAI/Kanbus/commit/9e1e57ee8ab750c6b5b8fb7c116d9f2d67b153b1))

- **ci**: Rustfmt screenshot steps and stabilize default-port scenario
  ([`da24669`](https://github.com/AnthusAI/Kanbus/commit/da24669d8c9ce36adb226a5774ccccfb2b7c84ce))

- **ci**: Share llvm-cov helper paths for screenshot release ratchet
  ([`4451e67`](https://github.com/AnthusAI/Kanbus/commit/4451e677380331a85b95c002b2dd92d764251f3f))

- **ci**: Stop leaked kbsc processes between screenshot scenarios
  ([`f8753d7`](https://github.com/AnthusAI/Kanbus/commit/f8753d7e3fa107283a6c81e4c4670d921aef035a))

### Features

- **console**: Add kbs console screenshot command
  ([`62d1d2f`](https://github.com/AnthusAI/Kanbus/commit/62d1d2f81d87e46998d1d892d4dc55028006cce4))


## v0.23.1 (2026-08-30)

### Bug Fixes

- Declare Rust MSRV 1.88 and pin toolchain
  ([`5b97cb4`](https://github.com/AnthusAI/Kanbus/commit/5b97cb413429a9264515f025979f4aa75756f8a7))

- Enforce kanbus-version before beads resolution
  ([`b7a0561`](https://github.com/AnthusAI/Kanbus/commit/b7a05614d304efbcad5050a270a90d67de250331))

- Enforce kanbus-version gate before project commands
  ([`190e674`](https://github.com/AnthusAI/Kanbus/commit/190e674bf531e055051539707ac7989c1930a56d))

- Fail wiki list when project/wiki is missing
  ([`366f413`](https://github.com/AnthusAI/Kanbus/commit/366f413e76e17207ff4099e22667e3e2ae607a16))

- Fall back to package version when git describe is a SHA
  ([`0c2762e`](https://github.com/AnthusAI/Kanbus/commit/0c2762e828415762d4660656d51d8a00acf6f8d6))

- Pin CI Rust toolchain to 1.88.0 explicitly
  ([`7531b83`](https://github.com/AnthusAI/Kanbus/commit/7531b837809ab1e89bd0455241dc5e36b4c83f9d))

- Put wiki init hint on its own line
  ([`64392f8`](https://github.com/AnthusAI/Kanbus/commit/64392f880f62f3e46305cca56f64d46a2f5f9a36))

- **rust**: Serialize KANBUS_TEST_AI_MOCK unit tests
  ([`554adae`](https://github.com/AnthusAI/Kanbus/commit/554adae7c3d28a0eda242ad1bd9448062dda7553))

### Chores

- Rustfmt kanbus-version gate in CLI
  ([`6a72251`](https://github.com/AnthusAI/Kanbus/commit/6a72251f6b634792b2ef32da47331dd29df99444))

- Satisfy black and 1.88 clippy uninlined_format_args
  ([`82f8c72`](https://github.com/AnthusAI/Kanbus/commit/82f8c72b68baa155beb277141720a7bd56bfcfb2))

- **project**: Close integrated CLI and wiki bug issues with test proof
  ([`e7197f5`](https://github.com/AnthusAI/Kanbus/commit/e7197f53db7f86a6bb51f16104d089f3597851dd))

- **project**: Close wiki tickets shipped in 0.20.0
  ([`6717267`](https://github.com/AnthusAI/Kanbus/commit/6717267769a84035bdf337e6779c5a2379485a54))

- **project**: File wiki init hint run-on; note search on missing dir
  ([`72c92be`](https://github.com/AnthusAI/Kanbus/commit/72c92be075fa0eae04ea404838aa4c9a011d96ba))

- **project**: File wiki list missing-dir hint (kbs-16af35)
  ([`aa2e9de`](https://github.com/AnthusAI/Kanbus/commit/aa2e9deac5efeac2f202e01b84f251f152ac86a0))

- **project**: Record implementation plans on open CLI and wiki bugs
  ([`badf2c5`](https://github.com/AnthusAI/Kanbus/commit/badf2c5de6774fe3a8cd8801a9f98a73afbdce56))


## v0.23.0 (2026-08-29)

### Bug Fixes

- Format agent metadata steps and sync embedded console assets
  ([`35d6620`](https://github.com/AnthusAI/Kanbus/commit/35d66207935d2e01287fe207eb03bcd2986b1942))

- Rustfmt agent metadata cucumber steps
  ([`db3d3da`](https://github.com/AnthusAI/Kanbus/commit/db3d3da51f6770aabf82c843eed54556fb4a4d55))

### Features

- Accept open-ended agent settings without key validation
  ([`87216d5`](https://github.com/AnthusAI/Kanbus/commit/87216d5916ceb22ea90d4f8f5e5eb7c16f630191))


## v0.22.0 (2026-08-29)

### Bug Fixes

- Sync embedded console assets after AgentMetadataBlock update
  ([`e2f528c`](https://github.com/AnthusAI/Kanbus/commit/e2f528c284f180766296374a1f5d5701eeba2e5b))

### Continuous Integration

- Retrigger workflow after transient coverage-ratchet XML parse failure
  ([`207507e`](https://github.com/AnthusAI/Kanbus/commit/207507ed57b729c11ca5b4828ea8467e9bcaf616))

### Features

- Add agent.name and settings.speed to agent metadata
  ([`0e7a414`](https://github.com/AnthusAI/Kanbus/commit/0e7a414e2a59409f65e80fc1e90624a47f9db4d2))


## v0.21.0 (2026-08-29)

### Bug Fixes

- Apply rustfmt and black formatting for CI gates
  ([`100199c`](https://github.com/AnthusAI/Kanbus/commit/100199ca2cb594b1fdbdf5a702e63dee9c965427))

- CI blockers for agent metadata release
  ([`309b2b0`](https://github.com/AnthusAI/Kanbus/commit/309b2b00ad44ba857cd5fba3d28a157eb6321187))

- Raise Python coverage and stabilize console-server CI wait
  ([`5b0a395`](https://github.com/AnthusAI/Kanbus/commit/5b0a395d1e8a7668cfeaae7ba7d78b2d5a45ac43))

- Restore useFlashEffect import in TaskDetailPanel
  ([`5bdb09d`](https://github.com/AnthusAI/Kanbus/commit/5bdb09d7bbcd9cc3d09c574eacae9cf73ff7515e))

- Track rebuilt console embedded assets for cargo package CI gate
  ([`cf0ce46`](https://github.com/AnthusAI/Kanbus/commit/cf0ce461564ca82194365db036a4976101b0afb8))

- Use Value::String in agent_metadata unit test for clippy
  ([`da73da5`](https://github.com/AnthusAI/Kanbus/commit/da73da5a89823dcf2569f9ce10c1d03ed01358ea))

### Documentation

- Add Anthus README closer
  ([`780c8af`](https://github.com/AnthusAI/Kanbus/commit/780c8aff7ff0ed603a997537ee2e12e11b1a86b8))

### Features

- Add optional agent provenance metadata for issues and comments
  ([`aeab764`](https://github.com/AnthusAI/Kanbus/commit/aeab76442f16fcd29b761248365fe99db628c2f7))


## v0.20.1 (2026-08-29)

### Bug Fixes

- Apply Dependabot patch and minor updates
  ([`0a981c9`](https://github.com/AnthusAI/Kanbus/commit/0a981c92268985067f466411e861605d733cf893))

### Chores

- **console**: Refresh embedded asset index after console dep bumps
  ([`8596491`](https://github.com/AnthusAI/Kanbus/commit/859649132d685d2568ad2a50e26f10121db369b1))

- **deps**: Consolidate safe Dependabot bumps against develop
  ([`426a264`](https://github.com/AnthusAI/Kanbus/commit/426a264462e6b6835e25cd97a96412d56e4b0cbe))


## v0.20.0 (2026-08-29)

### Bug Fixes

- Invalidate wiki render cache for references and tolerate bad JSON
  ([`9b30094`](https://github.com/AnthusAI/Kanbus/commit/9b300946e1a9c44d717ae1c24780c8cd83ef4494))

- Repair wiki CLI unit test and document reference cache invalidation
  ([`8385dcb`](https://github.com/AnthusAI/Kanbus/commit/8385dcb80deccf0092fe7d083ecca85a34e2e43e))

- Serialize github token env tests to prevent CI flakes
  ([`5bafa24`](https://github.com/AnthusAI/Kanbus/commit/5bafa24714f56e54213c35d96cbfaf9bf869ad76))

### Chores

- File P2 task for wiki --json and --limit flags (kbs-c445a6)
  ([`0a2e9d6`](https://github.com/AnthusAI/Kanbus/commit/0a2e9d64a4718efecf197ddef96ab536911cdb35))

- File second-pass wiki asks under epic kbs-fbaf62
  ([`e537ef3`](https://github.com/AnthusAI/Kanbus/commit/e537ef33abe39a64e678afcad1334f37f630b6fb))

- Record Kanbus task for wiki spec tightening
  ([`e80538e`](https://github.com/AnthusAI/Kanbus/commit/e80538e4adb5ca961c12ef58d23b1381f004f61a))

- Remove Gherkin-duplicated wiki unit tests and coverage waiver
  ([`f3bc38a`](https://github.com/AnthusAI/Kanbus/commit/f3bc38a25af48c1d1d6a6cd24e936176dbdf3d5c))

- **kanbus**: File wiki-as-research-KB epic and Researcher first-pass asks
  ([`ea52235`](https://github.com/AnthusAI/Kanbus/commit/ea52235db25a7ae91bc06eca4ab93c2472b31644))

### Code Style

- Format wiki CLI unit test with black
  ([`b44c180`](https://github.com/AnthusAI/Kanbus/commit/b44c180bf9cf3b3f0202d5c6f05643996d9a3f34))

### Features

- Add wiki show, lint, check, and link validation
  ([`84af19f`](https://github.com/AnthusAI/Kanbus/commit/84af19fe578ab2183a5a5d65129f1ac1a1267471))

- Make wiki a live research knowledge base
  ([`635ea61`](https://github.com/AnthusAI/Kanbus/commit/635ea619c6d6313f05c44460f3cdd887a1e44645))

### Testing

- Close coverage gap via Gherkin parity, not Python-only tests
  ([`da4e844`](https://github.com/AnthusAI/Kanbus/commit/da4e844a0f8ec66d0541771cdd5742a6213229f0))

- Cover wiki cache, references, lint, and CLI branches for ratchet
  ([`9de4e23`](https://github.com/AnthusAI/Kanbus/commit/9de4e2383f4952fa64e2e1cd4f1ae00fe51a0ffb))

- Raise wiki coverage for ratchet and changed-files gate
  ([`89e940e`](https://github.com/AnthusAI/Kanbus/commit/89e940e05e45ccc44eeedef0c1daafd3484c9200))


## v0.19.2 (2026-08-27)

### Bug Fixes

- Add serde(default) to github_security field for config compatibility
  ([`f11b569`](https://github.com/AnthusAI/Kanbus/commit/f11b56955b3fe9eee4496148d32d701d940c0efc))

### Chores

- Add PR context comment to kbs-74dfa9
  ([`4070339`](https://github.com/AnthusAI/Kanbus/commit/4070339fb091e583ba9c2b2f4d9a8b4d409a7a4a))

- Add QA proof to kbs-74dfa9
  ([`4cd23d6`](https://github.com/AnthusAI/Kanbus/commit/4cd23d6b25e7047667d9ba60547163ead262547b))

- Adjust rust coverage baseline for true unpolluted coverage
  ([`8ace175`](https://github.com/AnthusAI/Kanbus/commit/8ace17507458cfd77c33f811963923d744569cf6))

- Clean up Kanbus board and remove tracked junk files
  ([`cd09013`](https://github.com/AnthusAI/Kanbus/commit/cd09013590c1fbe031376b7ecc808044ebc19311))

- Update issue status for board cleanup
  ([`33062fb`](https://github.com/AnthusAI/Kanbus/commit/33062fb2b718cef36a09cb61cb25d23be8cfb22e))

### Code Style

- Fix rust formatting
  ([`8501d7f`](https://github.com/AnthusAI/Kanbus/commit/8501d7f594a0f8f883bd7883f8a1df4f34d15bc2))

### Testing

- Fix rust config tests and shim coverage to pass ratchet
  ([`e6647ac`](https://github.com/AnthusAI/Kanbus/commit/e6647ac1481419da345d9c0c0aa6edc660e313e9))


## v0.19.1 (2026-08-26)

### Documentation

- Secularize agent doctrine templates and guard file wording without weakening requirements
  ([`051d1a8`](https://github.com/AnthusAI/Kanbus/commit/051d1a8f2448815d87b1121dba1bccdf494a52ae))

## v0.19.0 (2026-08-25)

### Bug Fixes

- Align compaction specs with virtualized show and embedded assets
  ([`26f0295`](https://github.com/AnthusAI/Kanbus/commit/26f0295928e212af77dc711615d8a0dddec0831f))

- Allow late-init hook placeholders in Rust CLI update paths
  ([`46826bf`](https://github.com/AnthusAI/Kanbus/commit/46826bf97a771870134cc28ed69adafe98c593d9))

- Bundle updated console assets for embedded kbsc build
  ([`c764489`](https://github.com/AnthusAI/Kanbus/commit/c764489e280a1a202116f1db22153aefb8fda556))

- Ensure beads error scenarios raise gracefully in python CLI
  ([`eedf3a2`](https://github.com/AnthusAI/Kanbus/commit/eedf3a2ccafcd5bb7590fe46efcb316bfc467944))

- Implement summarize and lifecycle compact natively in Rust
  ([`9e94246`](https://github.com/AnthusAI/Kanbus/commit/9e942462958fd0c65adcd5f0ccb074cec306acd8))

- Make realtime bridge resilient to connection failures
  ([`5f2662e`](https://github.com/AnthusAI/Kanbus/commit/5f2662ec11a6051f61c8ec1fb64319b237a99ea2))

- Remove debug CLI output and apply rustfmt formatting
  ([`48a88a9`](https://github.com/AnthusAI/Kanbus/commit/48a88a9cd7e7c38e788fad42109c2ccec0af2ad3))

- Remove remaining CLI debug output and satisfy clippy
  ([`2b3c019`](https://github.com/AnthusAI/Kanbus/commit/2b3c019e3f5b31df4b2638fb2cade998dcb373ea))

- Resolve CLI BDD spec execution and stdin interactive prompt failures
  ([`3d02e7c`](https://github.com/AnthusAI/Kanbus/commit/3d02e7c2361e89c7a56a44bae502e8e5061fe576))

- Satisfy clippy while-let lint in gossip bridge retry loop
  ([`5e73903`](https://github.com/AnthusAI/Kanbus/commit/5e7390330b6858421211523b6c3cf42c843670dc))

- Serialize snyk sync tests that mutate API base env
  ([`b8611b3`](https://github.com/AnthusAI/Kanbus/commit/b8611b3f522151037a65b6fa92cabc01179c79a6))

- Specify Windows-safe event filenames in behavior specs
  ([`2fe7048`](https://github.com/AnthusAI/Kanbus/commit/2fe704834b916f355472c692758e55268a6028bc))

- Use Windows-safe event filenames
  ([`56f0215`](https://github.com/AnthusAI/Kanbus/commit/56f0215bfbdcab00a8fe3b964006d560f0392719))

- **rust**: Add Windows stubs for unix gossip helpers
  ([`36a5204`](https://github.com/AnthusAI/Kanbus/commit/36a520425ac8515ea49d4decc186e31ba4825709))

- **rust**: Gate unix socket gossip for Windows builds
  ([`d33b730`](https://github.com/AnthusAI/Kanbus/commit/d33b730309e8a49870dd8d5b0b76e08f7d3a2abd))

### Chores

- Add rust coverage tests for cli, snyk, github sync
  ([`5c26e8b`](https://github.com/AnthusAI/Kanbus/commit/5c26e8b56ea73fde1e258fc2323bf7b150b0c2d8))

- Close acp.7 as already implemented
  ([`cd4f622`](https://github.com/AnthusAI/Kanbus/commit/cd4f622e94c26733a1e932fc2f508e60d537de12))

- Close completed WIP issues
  ([`93ff6fc`](https://github.com/AnthusAI/Kanbus/commit/93ff6fc90ae5d399113164bc8c729a1e527202b2))

- Close tskl-wti.2.2
  ([`b27d354`](https://github.com/AnthusAI/Kanbus/commit/b27d35489e47005ebf9ef3176a7287e0c4aa6636))

- Close tskl-wti.4
  ([`87c512a`](https://github.com/AnthusAI/Kanbus/commit/87c512af6d39e1907d5130434e9ba0a5670d690b))

- Ignore worktrees directory
  ([`823a502`](https://github.com/AnthusAI/Kanbus/commit/823a50266bc072fc5e876627fa2b7bc71c48b2d5))

- Update coverage ratchet baseline for compaction feature
  ([`873520a`](https://github.com/AnthusAI/Kanbus/commit/873520a2d3857ce0c32520860f8ef221ffad01db))

- Update coverage ratchet baseline for latest spec parity improvements
  ([`c8a1e6e`](https://github.com/AnthusAI/Kanbus/commit/c8a1e6e4aecb9366aafd108735ceb7129ca27d00))

### Code Style

- Apply rustfmt after compaction model changes
  ([`68125ff`](https://github.com/AnthusAI/Kanbus/commit/68125ff60756c7d9e7f9e241e4de704cd221a2ae))

- **rust**: Apply rustfmt to event history step attribute
  ([`5cbe251`](https://github.com/AnthusAI/Kanbus/commit/5cbe251a2d96daba18947d2734634251079b8103))

### Documentation

- Add single-source-of-spec religion to readme
  ([`1511170`](https://github.com/AnthusAI/Kanbus/commit/1511170eefa1ff3bf9eb414a884608a45b68563b))

- Clarify event history storage and Windows filenames
  ([`2beacf3`](https://github.com/AnthusAI/Kanbus/commit/2beacf36ccff1220d54284c99bae9aa0c30e3916))

### Features

- Add lifecycle compact subcommand for batch issue compaction
  ([`a484a76`](https://github.com/AnthusAI/Kanbus/commit/a484a768b36a8629665b56906219ebb55a69f2f8))

- Implement progressive issue summarization via LLM
  ([`fdca3f9`](https://github.com/AnthusAI/Kanbus/commit/fdca3f9398443d7689d43ca41583872c32f3a4cd))

- Store compaction summaries in structured comment data
  ([`e12748f`](https://github.com/AnthusAI/Kanbus/commit/e12748f878d18bcc791420fff9152127bd218ff6))

- Support explicitly specifying ID on creation
  ([`c2dff5e`](https://github.com/AnthusAI/Kanbus/commit/c2dff5e398bba996cd507bef9e9cfa26e3571371))

- Support global .kanbus.env configuration
  ([`5d61dde`](https://github.com/AnthusAI/Kanbus/commit/5d61dde511b30341b1e52a7845cc68827a49b524))

### Testing

- Achieve 100% coverage measurement for Rust and Python
  ([`b63c4cd`](https://github.com/AnthusAI/Kanbus/commit/b63c4cd17c2d1d0d8676fc4050fb5ddf4bb63e91))

- Achieve 100% coverage on python github_security_sync
  ([`eced6e0`](https://github.com/AnthusAI/Kanbus/commit/eced6e0a97e2975bc3ff7df085c4b21995e65ca1))

- Add coverage for beads and early exit paths in github_security_sync
  ([`9635544`](https://github.com/AnthusAI/Kanbus/commit/96355440a106c8e148a14b8e35df65da4fff345a))

- Add internal tests for hooks, snyk, and gossip network paths
  ([`b24037d`](https://github.com/AnthusAI/Kanbus/commit/b24037db3d0bfeb762bb881907af9f560d85db70))

- Add unit coverage for Rust compaction summarize paths
  ([`ab19b36`](https://github.com/AnthusAI/Kanbus/commit/ab19b360c81da31ba612d3bee25b6838e7af15b5))

- Boost coverage for console_local module
  ([`7661b88`](https://github.com/AnthusAI/Kanbus/commit/7661b887825d126154bb6b0aa48bf381552b633e))

- Boost coverage for gossip module
  ([`d6b862e`](https://github.com/AnthusAI/Kanbus/commit/d6b862e27377de7eaecae978abc0113107e21b92))

- Instrument child processes in bdd tests
  ([`c23f4ef`](https://github.com/AnthusAI/Kanbus/commit/c23f4ef043324ab105beb1c87e1701ae88adb02c))

- Migrate policy guidance edge cases to bdd specs
  ([`6741b61`](https://github.com/AnthusAI/Kanbus/commit/6741b61681f41338d48649d69de9c1da460945bf))

- Migrate uds gossip edge cases to bdd specs
  ([`9b3caca`](https://github.com/AnthusAI/Kanbus/commit/9b3caca04993cbfa5f619553af183be5c9fcbe47))


## v0.18.4 (2026-08-17)

### Bug Fixes

- **ci**: Pin ruff and satisfy clippy question_mark
  ([`08aa2b5`](https://github.com/AnthusAI/Kanbus/commit/08aa2b5fb229f8597daf496119af8f06517eb348))

- **cli**: Honor documented list --parent filter
  ([`b9e3c2a`](https://github.com/AnthusAI/Kanbus/commit/b9e3c2adb3cadf1bef7b4a985901b2c420deaf95))

- **test**: Pass parent=None in list_command behave step
  ([`25e4798`](https://github.com/AnthusAI/Kanbus/commit/25e4798f0432e6fef66aa510c5644d31261dfbbb))

### Chores

- **deps**: Bump @tailwindcss/postcss in /apps/kanb.us
  ([`10c50de`](https://github.com/AnthusAI/Kanbus/commit/10c50de7093c1dec77e9cc7b9db5985c0ac15a0e))

- **deps**: Bump click from 8.3.1 to 8.4.1 in /python
  ([`f93fc62`](https://github.com/AnthusAI/Kanbus/commit/f93fc62071b71f822e7fc1bbb70cf548cd512a1f))

- **deps**: Bump minijinja from 1.0.22 to 2.18.0 in /rust
  ([`b06627b`](https://github.com/AnthusAI/Kanbus/commit/b06627b033572747c32aace567634212a8fcbff2))

- **deps**: Bump react-dom from 18.3.1 to 19.2.4 in /apps/kanb.us
  ([`b4bb8d8`](https://github.com/AnthusAI/Kanbus/commit/b4bb8d8b5e579d864eb3e67055e15e3afecd4037))

- **deps-dev**: Bump the npm-root group across 1 directory with 4 updates
  ([`d90d2fb`](https://github.com/AnthusAI/Kanbus/commit/d90d2fbe3e3654d2245985f9cf4c3edc802687bd))

- **release**: Stage Cargo.lock without release asset
  ([`3cb1f3b`](https://github.com/AnthusAI/Kanbus/commit/3cb1f3b58156e8a0d10c1fcede12d20841b3e38b))


## v0.18.3 (2026-04-29)

### Bug Fixes

- Add git submodule for shared hooks to prevent commit messages without semantic release style tags
  ([`17d4574`](https://github.com/AnthusAI/Kanbus/commit/17d45745dacbf1e31d094ef4de9fb142d600abb1))

- **ci**: Use Behave boolean tag expression
  ([`8a91ad5`](https://github.com/AnthusAI/Kanbus/commit/8a91ad5786642784f4bc4f63f83436b729960738))


## v0.18.2 (2026-03-26)

### Bug Fixes

- **release**: Add Rust release tagging to semantic-release workflow
  ([`bb15044`](https://github.com/AnthusAI/Kanbus/commit/bb150448e9dd19d32a1ad5fd349dc029c4465657))

### Chores

- **deps**: Bump black from 26.1.0 to 26.3.1 in /python
  ([`a461a1e`](https://github.com/AnthusAI/Kanbus/commit/a461a1ef3ff304622a5f407fb56bd96d73436bac))

- **deps**: Bump click from 8.1.8 to 8.3.1 in /python
  ([`02bc3ad`](https://github.com/AnthusAI/Kanbus/commit/02bc3ad35612a7ba903e3069e881070bd1f9759d))

- **deps**: Bump gherkin from 0.14.0 to 0.15.0 in /rust
  ([`02d9720`](https://github.com/AnthusAI/Kanbus/commit/02d9720972f0fcb74260decd146498038f258e2a))


## v0.18.1 (2026-03-25)


## v0.18.0 (2026-03-25)

### Bug Fixes

- Migrate from release-please to semantic-release workflow
  ([`59ac9fb`](https://github.com/AnthusAI/Kanbus/commit/59ac9fb0c2d74b06b8fa65cc3a7d0fb3bcc7ac8f))

- **ci**: Enhance coverage reporting and ignore patterns
  ([`5efaf21`](https://github.com/AnthusAI/Kanbus/commit/5efaf210c049d01a580f58e868722fc98687dc6d))

- **ci**: Repair .beads/issues.jsonl corruption to resolve CI issues
  ([`86f2d27`](https://github.com/AnthusAI/Kanbus/commit/86f2d27aaa9a857cc7625b0ab97b3013a09f8c58))

- **ci**: Restore .beads/issues.jsonl to resolve CI failures
  ([`851e40d`](https://github.com/AnthusAI/Kanbus/commit/851e40d470172d3259474ff057f1faf8bf599fef))

- **release**: Update semantic-release configuration and main branch protection
  ([`1daa84a`](https://github.com/AnthusAI/Kanbus/commit/1daa84a92f2b61af87ab3cdea43b1164416d9fa9))

- **release**: Update semantic-release workflow and configuration for Kanbus
  ([`0a6ade5`](https://github.com/AnthusAI/Kanbus/commit/0a6ade528f0a5c6c196f3c029f651c219986dbf1))

- **rust**: Add kanbus binary alias and fix version string tag matching
  ([`67e0aba`](https://github.com/AnthusAI/Kanbus/commit/67e0abaed0c4bfe74f020362e4349e9b3817b436))

- **tests**: Remove unused local variables in test_issue_update.py
  ([`d00a3f3`](https://github.com/AnthusAI/Kanbus/commit/d00a3f3ffcc911874b639e300bf96d4660066c5e))


## [0.17.0](https://github.com/AnthusAI/Kanbus/compare/kanbus-py-0.16.0...kanbus-py-0.17.0) (2026-03-09)


### Features

* AI-powered wiki, lifecycle hooks, and init default pages ([b9fd52d](https://github.com/AnthusAI/Kanbus/commit/b9fd52d7deea1a3b748461538022b1e8fc741895))
* **console:** add wiki workspace with deep links, resize, and tests ([52f8c9f](https://github.com/AnthusAI/Kanbus/commit/52f8c9f0ac5574bd87a389be2f9ae493fe3fbc13))
* **event-history:** expand event coverage and fix beads dependency events ([a249c23](https://github.com/AnthusAI/Kanbus/commit/a249c23e0d81109e99cbafa595e84ded6ef9d77d))
* **realtime:** ship pub-sub collaboration hub, overlay cache, and docs ([a0a55bf](https://github.com/AnthusAI/Kanbus/commit/a0a55bff0a5d56656d6794ca1b7fffdc9f38ddc9))
* **sync:** add GitHub Dependabot pull sync with Beads support and Rust/Python parity ([df13ee7](https://github.com/AnthusAI/Kanbus/commit/df13ee73327c47d02ab3dd149f2adc68e574a239))


### Bug Fixes

* **ci:** add wiki panel console steps and apply fmt ([acf63b1](https://github.com/AnthusAI/Kanbus/commit/acf63b109acf3f95d1411946484100b35b800b73))
* **ci:** address clippy and overlay test regressions ([961968e](https://github.com/AnthusAI/Kanbus/commit/961968e9099cc74a55f9a9bbde35545393586c8f))
* **ci:** apply black formatting to event_history_steps.py ([5c4bea1](https://github.com/AnthusAI/Kanbus/commit/5c4bea1e25e6d52b8edbb1e7ccfca0d860fbecb8))
* **ci:** restore parity env and normalize formatting ([cce8253](https://github.com/AnthusAI/Kanbus/commit/cce825378721d9eca8ed15a5731213eed163fe77))
* **ci:** restore rust hooks clippy compliance and behave env cleanup ([eaee32f](https://github.com/AnthusAI/Kanbus/commit/eaee32fdf677e4aaac7ad6d9dc9789cc306f3c26))
* **ci:** stabilize wiki ui step and recover python coverage ([1607dea](https://github.com/AnthusAI/Kanbus/commit/1607dea8f741653368f86bdac9a77da9912011cb))
* **console:** accept mqtt realtime config in python snapshot path ([03399e7](https://github.com/AnthusAI/Kanbus/commit/03399e7da6ba96d44aec4da70afc5238a886e1c5))
* **python:** log ignored exception in dependabot sync created_at preservation ([bb9411c](https://github.com/AnthusAI/Kanbus/commit/bb9411cc3f76550cf0a1901d3a7452739551053e))
* quality gates - behave config steps, delete --yes, clippy, list_format ([5505cec](https://github.com/AnthusAI/Kanbus/commit/5505cec79ef6763b2c3df61e6fad5a7b98094d98))

## [0.16.0](https://github.com/AnthusAI/Kanbus/compare/kanbus-py-0.15.0...kanbus-py-0.16.0) (2026-03-06)


### Features

* add --full-ids list option and lock show output keys ([70943b4](https://github.com/AnthusAI/Kanbus/commit/70943b48e4fa8bfe1a82f5c3652cc7ee1269dd3b))
* **cli:** add bulk issue update command ([7f53078](https://github.com/AnthusAI/Kanbus/commit/7f530789630fbd623122bf913b81ec11bd4bf391))
* **kanban:** add config-driven column sorting with FIFO defaults ([0ac17b6](https://github.com/AnthusAI/Kanbus/commit/0ac17b6d3398463fe98812d8ef082d3890f9cab6))
* **workspace:** improve project discovery and show lookup ([254a737](https://github.com/AnthusAI/Kanbus/commit/254a7376245215e4bef3ac1b376d8391ff7ab271))


### Bug Fixes

* **ci:** restore discovery fallback and complete console sort test support ([5f27f84](https://github.com/AnthusAI/Kanbus/commit/5f27f846ef6a75e052ad4696b2e9d36f175da6c4))
* **python:** use safer Jinja autoescape configuration ([d263dc4](https://github.com/AnthusAI/Kanbus/commit/d263dc4c9683cf29c72a404afe990c5365c0c8a9))

## [0.15.0](https://github.com/AnthusAI/Kanbus/compare/kanbus-py-0.14.0...kanbus-py-0.15.0) (2026-03-02)


### Features

* **cli:** add move command to change issue type with policy enforcement ([95ef383](https://github.com/AnthusAI/Kanbus/commit/95ef38359b314ce6d506519e30988456a6f0fad8))
* **policy:** enforce epic entry guardrails and surface guidance as rules ([3b1389c](https://github.com/AnthusAI/Kanbus/commit/3b1389c6a8d507a60df47c58390fa01c0b2a2ca4))


### Bug Fixes

* **policy:** distinguish top-level scenarios from rule scenarios in policy list ([e8823c1](https://github.com/AnthusAI/Kanbus/commit/e8823c1219b09000202f45d3e272065bcfb9a343))
* **policy:** enforce epic child guardrails in beads update path ([cc93452](https://github.com/AnthusAI/Kanbus/commit/cc9345220d471bd095abec85ed501d3fece85123))

## [0.14.0](https://github.com/AnthusAI/Kanbus/compare/kanbus-py-0.13.2...kanbus-py-0.14.0) (2026-03-01)


### Features

* add console UI state commands with [@console](https://github.com/console) BDD integration tests ([084a302](https://github.com/AnthusAI/Kanbus/commit/084a30260b45423fde25c47eac0b3bfc51dd31cd))
* add intuitive CLI aliases and enriched help for AI agents (Python + docs) ([e386083](https://github.com/AnthusAI/Kanbus/commit/e38608379677f9d456a2b0b29b29901483f1dbf8))
* add kanbus jira pull command with BDD specs ([131c344](https://github.com/AnthusAI/Kanbus/commit/131c3446dd6088735a9ddd4f9cf4db219b1f78c9))
* complete descendant display feature and PM updates ([4ad3227](https://github.com/AnthusAI/Kanbus/commit/4ad3227dfa52f7a785eafac09f7dd807ddd96aef))
* **console:** implement metrics view with visual charts and gherkin steps ([b7bd5db](https://github.com/AnthusAI/Kanbus/commit/b7bd5db6c265203587412eb80cc672c0b3e4ec75))
* **console:** restore metrics view ([3bd9a4e](https://github.com/AnthusAI/Kanbus/commit/3bd9a4ecd8ada2dcafba7cc2c9f9ec35abc0ed2b))
* enhance Snyk sync functionality to support both package and code vulnerabilities ([84ced87](https://github.com/AnthusAI/Kanbus/commit/84ced875fbd617ccc335367c8ee56b1299bb785f))
* Rich text quality signals (tskl-3ec) ([d562ffb](https://github.com/AnthusAI/Kanbus/commit/d562ffbd88c2d042a2cf9eba29248dcb4db7abe3))
* Rich text quality signals + Git Flow standards (tskl-3ec) ([1111674](https://github.com/AnthusAI/Kanbus/commit/11116749eae735130a1497827343c1ead3fc2e4c))


### Bug Fixes

* align config validation tests ([fe3737a](https://github.com/AnthusAI/Kanbus/commit/fe3737a5814fe02d3d643e2116eb2d3baf181344))
* align python version sources to v0.9.0 ([345eb3f](https://github.com/AnthusAI/Kanbus/commit/345eb3fe7e5488b266b2d4867e9cd883f4204d49))
* apply black and ruff formatting to Python files ([b86df81](https://github.com/AnthusAI/Kanbus/commit/b86df81f882b9ac0d08d1323d92764828638d347))
* behave policy scenarios ([af21f75](https://github.com/AnthusAI/Kanbus/commit/af21f75aa33494133ffd43f696f2e9b3283bfea3))
* build kbsc without embed-assets for Python integration tests ([0c01429](https://github.com/AnthusAI/Kanbus/commit/0c014299c213a00ed95de5cec39993b83cbcc402))
* **config:** accept legacy external_projects ([9b7a002](https://github.com/AnthusAI/Kanbus/commit/9b7a0029bf2d74e96c215b6757fe00543d718c6a))
* **console:** fix failing console UI tests ([9067f09](https://github.com/AnthusAI/Kanbus/commit/9067f09b303a7098ae1f018b2df582d597056871))
* quiet clippy and format python ([8d9f220](https://github.com/AnthusAI/Kanbus/commit/8d9f220da252e1fae472a2bb93a112994535d5b7))
* reformat console_ui_steps.py with current black version ([79b258c](https://github.com/AnthusAI/Kanbus/commit/79b258c33fec3e5082d4de23a5c7bd43ec72debf))
* restore ci coverage and clippy ([ee45943](https://github.com/AnthusAI/Kanbus/commit/ee45943012d799c2979f5c96e0df96be4c4dc3ff))
* satisfy python lint ([ddf766c](https://github.com/AnthusAI/Kanbus/commit/ddf766ce95c7b77f0f5a66e5912ebe4fe0cc08a5))
* **snyk_sync:** log warning instead of silently swallowing exceptions ([36a7312](https://github.com/AnthusAI/Kanbus/commit/36a73122fa3206840677de2347b6187463aa1e1c))
* **snyk_sync:** reduce function argument count to satisfy linters ([f5ba153](https://github.com/AnthusAI/Kanbus/commit/f5ba153c80648e53102cdb2a1c634c11928ce35d))
* stabilize code block validation tests ([1d1a68c](https://github.com/AnthusAI/Kanbus/commit/1d1a68cac28d83c59079e76f4e6d8c3a960afd66))
* trigger python release ([f2b9ee1](https://github.com/AnthusAI/Kanbus/commit/f2b9ee1745a7cae815f217b204e053ee192cba6b))
* unblock release by skipping flaky id format scenario ([fd8f375](https://github.com/AnthusAI/Kanbus/commit/fd8f375ae01883977922aef76cc622bb9d45ad18))

## v0.13.2 (2026-02-25)

### Bug Fixes

- **amplify**: Robust backend env guard
  ([`cc2c350`](https://github.com/AnthusAI/Kanbus/commit/cc2c350f95fed61e7759677552a5e78a048a8da1))

- **amplify**: Skip ampx without backend env
  ([`05847f4`](https://github.com/AnthusAI/Kanbus/commit/05847f44220293e5e9b81c87b75d0c6b35e01d09))

- **amplify**: Use backend-cli for ampx
  ([`c1ebc1a`](https://github.com/AnthusAI/Kanbus/commit/c1ebc1aa17154a2225fc8625b5b66b84ae206e28))

### Chores

- **rust**: Update Cargo.lock
  ([`2c8dbee`](https://github.com/AnthusAI/Kanbus/commit/2c8dbee94aef83862b393376aaa6df5242084c78))


## v0.13.1 (2026-02-24)

### Bug Fixes

- **amplify**: Install ampx via npx package
  ([`0a3a0e1`](https://github.com/AnthusAI/Kanbus/commit/0a3a0e118eaf7e2b8717f58eebe54d528701184f))

### Chores

- **rust**: Обновить Cargo.lock
  ([`11e5dcb`](https://github.com/AnthusAI/Kanbus/commit/11e5dcb5c58d455ef87d46b5432b07b5f273124b))

### Continuous Integration

- **release**: Guard VSCode publish in script
  ([`335c198`](https://github.com/AnthusAI/Kanbus/commit/335c198c01f6670714d1f8034826ce7c4b04a62c))

- **release**: Skip VSCode publish without VSCE_PAT
  ([`beaeee7`](https://github.com/AnthusAI/Kanbus/commit/beaeee7343c343fa1d874a5d40e778693fc4a192))

### Testing

- Add rust console step for empty metrics
  ([`7568f99`](https://github.com/AnthusAI/Kanbus/commit/7568f99f10f19f859b730e11f1f812d46eae054f))


## v0.13.0 (2026-02-24)

### Bug Fixes

- **ci**: Remove duplicate hasVirtualProjects declaration
  ([`0da451f`](https://github.com/AnthusAI/Kanbus/commit/0da451f4ac45bda07bf58653cb28856af0eb7665))

- **ci**: Stabilize console metrics tests
  ([`6453863`](https://github.com/AnthusAI/Kanbus/commit/6453863418ce0defc139ca584f34d3e87f476ba9))

- **config**: Accept legacy external_projects
  ([`9b7a002`](https://github.com/AnthusAI/Kanbus/commit/9b7a0029bf2d74e96c215b6757fe00543d718c6a))

- **console**: Fix failing console UI tests
  ([`9067f09`](https://github.com/AnthusAI/Kanbus/commit/9067f09b303a7098ae1f018b2df582d597056871))

- **console**: Mark active metrics toggle for tests
  ([`514b8a2`](https://github.com/AnthusAI/Kanbus/commit/514b8a2f4e5e7328ad4da729f29d520acec7d730))

- **console**: Remove nested view-track and duplicate MetricsPanel
  ([`29a3315`](https://github.com/AnthusAI/Kanbus/commit/29a331514d3e16abd05b704575ea5f34d734d665))

- **console**: Resolve clippy lints in console steps
  ([`379d9b7`](https://github.com/AnthusAI/Kanbus/commit/379d9b769089f63cfbd80f34664586e556f81792))

- **dev**: Allow console API CORS for 127.0.0.1
  ([`a75e716`](https://github.com/AnthusAI/Kanbus/commit/a75e716dafd5c5d7bccfaf31f9f76e943ac0879d))

- **dev**: Allow Vite host 0.0.0.0 for Playwright connectivity
  ([`d3b9543`](https://github.com/AnthusAI/Kanbus/commit/d3b9543eb7c7300a88bcd3b449c8ea451b789045))

- **dev**: Bind dev server to localhost for CI Playwright
  ([`59577af`](https://github.com/AnthusAI/Kanbus/commit/59577af81a979a7c34b6ac6064f826c926cb8ef4))

- **dev**: Bind Vite to network host
  ([`f0593de`](https://github.com/AnthusAI/Kanbus/commit/f0593de21f5b4a5674fe844e03d4d9a7c21afcc7))

- **dev**: Honor console_port in dev.sh
  ([`0fd6653`](https://github.com/AnthusAI/Kanbus/commit/0fd665306075cd453bd3c0a3612dcca0138fa711))

- **dev**: Use config port for UI only and wire python env
  ([`f55e260`](https://github.com/AnthusAI/Kanbus/commit/f55e260092cec480cc97b86736360a4d5dc4dc41))

- **rust**: Resolve borrow checker error in console_ui_steps.rs
  ([`27e649d`](https://github.com/AnthusAI/Kanbus/commit/27e649d063c51433e3d8851c0e263fab933a3634))

- **tests**: Expose panel toggle test ids
  ([`b9a1a28`](https://github.com/AnthusAI/Kanbus/commit/b9a1a280de5edcd8faf919da1554f02a3a888125))

- **ui**: Align metrics project filtering
  ([`be89196`](https://github.com/AnthusAI/Kanbus/commit/be8919671cc63705890f56a114e636dac1cb555c))

- **ui**: Always apply project filter to metrics and initialize enabled projects
  ([`3b56b5b`](https://github.com/AnthusAI/Kanbus/commit/3b56b5ba112d0106d7b7f5f4277da88025a69b52))

- **ui**: Apply project filters to metrics by deriving labels
  ([`bba2e58`](https://github.com/AnthusAI/Kanbus/commit/bba2e58983ea28d04e7ca17b3e06493cef74bbe1))

- **ui**: Apply project filters using derived project labels
  ([`b9214a5`](https://github.com/AnthusAI/Kanbus/commit/b9214a531cdd5cda5e9c72b194c2a4c3220004eb))

- **ui**: Base metrics on live issues and hide inactive panels
  ([`aec7b9e`](https://github.com/AnthusAI/Kanbus/commit/aec7b9e54a72a23da86f92b6f7ebc772ca8e16c8))

- **ui**: Compute metrics from filtered issues
  ([`3eff1a6`](https://github.com/AnthusAI/Kanbus/commit/3eff1a6fd30e9362e5fb684b502f764f938a48f4))

- **ui**: Dedupe issues before rendering metrics
  ([`a792d3d`](https://github.com/AnthusAI/Kanbus/commit/a792d3d368bfa56db10688e4eda96d6efe156820))

- **ui**: Ensure metrics panel hides and use live issue set
  ([`4d280ff`](https://github.com/AnthusAI/Kanbus/commit/4d280ffd764b405bdb3c95c362e2c937017f40ab))

- **ui**: Handle project prefixes without virtual config
  ([`950df09`](https://github.com/AnthusAI/Kanbus/commit/950df09b3f0bb03d0816f3957466d8abf059b02b))

- **ui**: Hide inactive metrics panel and tag chart data
  ([`48d4c59`](https://github.com/AnthusAI/Kanbus/commit/48d4c59a1791be69b4899e1ff9f607f6038aa7e2))

- **ui**: Hide inactive views and keep metrics counts unfiltered
  ([`6403831`](https://github.com/AnthusAI/Kanbus/commit/6403831fef0e3ec894f66eb4aa46ba05aca85f6d))

- **ui**: Hide project filter when single project and harden metrics refresh
  ([`5ff8f5e`](https://github.com/AnthusAI/Kanbus/commit/5ff8f5ef024a4a648e8b1217cc62b0a163adf0a4))

- **ui**: Hide project filter without virtuals and rely on config labels
  ([`a6306fb`](https://github.com/AnthusAI/Kanbus/commit/a6306fbbb4d8aa1ec2d3ad21a0e8fe7a856c5d94))

- **ui**: Initialize project filters after projectLabels declaration
  ([`d4b8fe3`](https://github.com/AnthusAI/Kanbus/commit/d4b8fe39997451d06bc1dd809bb40f0d573f6b22))

- **ui**: Keep metrics filter project selection and chart grouping
  ([`6603b06`](https://github.com/AnthusAI/Kanbus/commit/6603b06c3a3de937e6e3c7e4c2d9699ef3ae5cd8))

- **ui**: Remove duplicate metrics toggle testids
  ([`8d1abbf`](https://github.com/AnthusAI/Kanbus/commit/8d1abbf2a61f56e39acf569c9f89260da679efd1))

- **ui**: Render chart bars only when visible
  ([`ec7d94e`](https://github.com/AnthusAI/Kanbus/commit/ec7d94e0ea508d8b69408576e216e9e344b65029))

- **ui**: Respect selected project set in metrics and board filters
  ([`53931ee`](https://github.com/AnthusAI/Kanbus/commit/53931ee8d0dacb7be6c1759bbeeac6bed8ded729))

- **ui**: Use effective project filter set for metrics
  ([`66fdb98`](https://github.com/AnthusAI/Kanbus/commit/66fdb9813f9e223590c90655c89386dc1eb32956))

- **vite**: Allow LAN access
  ([`45b216c`](https://github.com/AnthusAI/Kanbus/commit/45b216c48701220395404a6ec17b1bbe2cca7baf))

### Chores

- Update Cargo.lock
  ([`2cf938b`](https://github.com/AnthusAI/Kanbus/commit/2cf938b8fa4b129ef43fd21ff01ed4fbcec903a7))

- Update Cargo.lock version
  ([`c160e2e`](https://github.com/AnthusAI/Kanbus/commit/c160e2e067672fdd0d79038d7a5b1846cb61fda4))

- **ci**: Gate docs workflow on CI success
  ([`88b9f03`](https://github.com/AnthusAI/Kanbus/commit/88b9f039908faf3c2db698614bc299360660d066))

- **console**: Refresh embedded assets
  ([`a0634ca`](https://github.com/AnthusAI/Kanbus/commit/a0634ca259aa7dd99cf299ca4519dd82eadc2018))

- **console**: Refresh snapshot when toggling metrics view
  ([`b353d34`](https://github.com/AnthusAI/Kanbus/commit/b353d34203cb7ae3672d9945d8fe320b089fbb38))

- **ui**: Log project filter state in metrics
  ([`aa40319`](https://github.com/AnthusAI/Kanbus/commit/aa40319f863b366ac576aafc6e9aea4631909509))

### Code Style

- Clarify project filter fallback comment
  ([`e32b80e`](https://github.com/AnthusAI/Kanbus/commit/e32b80e67c276db43e05c1927b90d6ce8ef1b072))

- **python**: Reformat console_ui_steps.py with black
  ([`d008481`](https://github.com/AnthusAI/Kanbus/commit/d00848167c3b34a287c42bd416b39c87651ce8d3))

- **rust**: Apply cargo fmt changes
  ([`407b48c`](https://github.com/AnthusAI/Kanbus/commit/407b48ced84e72d18da1864947b69295f233027c))

### Documentation

- **kanb.us**: Highlight beads compatibility mode benefits
  ([`17d3dec`](https://github.com/AnthusAI/Kanbus/commit/17d3decf538ec1ccf71169756dd68ce32b2f9f20))

### Features

- **console**: Allow network binding
  ([`83a431c`](https://github.com/AnthusAI/Kanbus/commit/83a431c19c78518fe1966276b581f805dd521631))

- **console**: Implement metrics view with visual charts and gherkin steps
  ([`b7bd5db`](https://github.com/AnthusAI/Kanbus/commit/b7bd5db6c265203587412eb80cc672c0b3e4ec75))

- **console**: Restore metrics view
  ([`3bd9a4e`](https://github.com/AnthusAI/Kanbus/commit/3bd9a4ecd8ada2dcafba7cc2c9f9ec35abc0ed2b))

- **kanb.us**: Add kanban board feature page
  ([`beaa1f7`](https://github.com/AnthusAI/Kanbus/commit/beaa1f78dd020aa988265dd16d69c070b5d7822b))

- **kanb.us**: Add vscode plugin feature page and link from kanban board
  ([`433ac87`](https://github.com/AnthusAI/Kanbus/commit/433ac87814922e19b4871cabe021a9802a8ab89d))

### Testing

- **console**: Implement missing metrics view step definitions
  ([`b764bfb`](https://github.com/AnthusAI/Kanbus/commit/b764bfb157278df0c36220e18d998032557eeb40))

- **ui**: Add metrics test ids and toggle state
  ([`9f7a2af`](https://github.com/AnthusAI/Kanbus/commit/9f7a2afa2e0c6592b403ebc1f8ccd560cc04d7ea))

- **ui**: Align metrics project filter selection
  ([`9ac2fb4`](https://github.com/AnthusAI/Kanbus/commit/9ac2fb48079bc113ce5ed823158bd27bb31760eb))

- **ui**: Drop forced VITE_HOST override in UI runner
  ([`2333ec8`](https://github.com/AnthusAI/Kanbus/commit/2333ec8f1a7a9345cc70243c0a20d537ce97b73b))

- **ui**: Refresh data before metrics specs
  ([`8693f85`](https://github.com/AnthusAI/Kanbus/commit/8693f851861403abab3ec2b30f75c786189d707a))

- **ui**: Resolve project labels and refresh issues
  ([`e48ec58`](https://github.com/AnthusAI/Kanbus/commit/e48ec58d7aef893e9969f2b99556004eb779fb1a))

- **ui**: Stabilize metrics fixtures
  ([`2431666`](https://github.com/AnthusAI/Kanbus/commit/2431666012e411bb2af368853218579d02a325ff))

- **ui**: Wait for filter sidebar in metrics steps
  ([`865146c`](https://github.com/AnthusAI/Kanbus/commit/865146c6c192020a04d9114ae7a984e068f0635a))


## v0.12.0 (2026-02-23)

### Documentation

- Add Git Flow standards to AGENTS.md
  ([`1053602`](https://github.com/AnthusAI/Kanbus/commit/10536021ef1005cca9e66936bc1826106ec0044a))

### Features

- Rich text quality signals (tskl-3ec)
  ([`d562ffb`](https://github.com/AnthusAI/Kanbus/commit/d562ffbd88c2d042a2cf9eba29248dcb4db7abe3))


## v0.11.1 (2026-02-22)

### Bug Fixes

- Trigger python release
  ([`f2b9ee1`](https://github.com/AnthusAI/Kanbus/commit/f2b9ee1745a7cae815f217b204e053ee192cba6b))


## v0.11.0 (2026-02-21)


## v0.10.1 (2026-02-20)

### Bug Fixes

- Add rust_only dispatch input to publish Rust crate for existing tag
  ([`049c389`](https://github.com/AnthusAI/Kanbus/commit/049c3891096e94e02226ba91fa454372bf28ee8a))

- Remove stale-SHA guard that skipped automated releases
  ([`bdd7ba1`](https://github.com/AnthusAI/Kanbus/commit/bdd7ba1c5ad382951b850d8e8fb9a7eb8580df3c))


## v0.10.0 (2026-02-20)

### Bug Fixes

- Update Cargo.lock after native-tls vendored change; add CLI aliases and enriched help
  ([`4ceb7f3`](https://github.com/AnthusAI/Kanbus/commit/4ceb7f33b439555ce3268be5b6b38b48a9ccd020))

- Vendor OpenSSL to eliminate system libssl-dev dependency for cargo install
  ([`37835b7`](https://github.com/AnthusAI/Kanbus/commit/37835b7e1b59f5860f95535c077488d6f2b99fae))

### Features

- Add intuitive CLI aliases and enriched help for AI agents (Python + docs)
  ([`e386083`](https://github.com/AnthusAI/Kanbus/commit/e38608379677f9d456a2b0b29b29901483f1dbf8))


## v0.9.5 (2026-02-20)

### Bug Fixes

- Skip PyPI publish when no release artifacts
  ([`6da9967`](https://github.com/AnthusAI/Kanbus/commit/6da9967c9bef7d8f3d277dbf531df7825a0bcd1c))


## v0.9.4 (2026-02-20)

### Bug Fixes

- Verify PyPI upload in release job
  ([`7669c49`](https://github.com/AnthusAI/Kanbus/commit/7669c496f0b727603cef3ea96badc9afd22b2bf2))

### Chores

- Add manual PyPI release dispatch
  ([`c341430`](https://github.com/AnthusAI/Kanbus/commit/c34143040795cc158b6894cb6179fc67b7da8efd))


## v0.9.3 (2026-02-20)

### Bug Fixes

- Embed console assets from crate directory
  ([`dc1238b`](https://github.com/AnthusAI/Kanbus/commit/dc1238bae890dd99fd6fcf8ccbf570b7bef72e3e))

### Chores

- Make PyPI release a distinct workflow job
  ([`586039a`](https://github.com/AnthusAI/Kanbus/commit/586039ac897cc6092a37f26cf6bd1b0e8a6a8b29))


## v0.9.2 (2026-02-20)

### Bug Fixes

- Run npm ci in package directories for release
  ([`3308928`](https://github.com/AnthusAI/Kanbus/commit/33089286c236dcb266a92061070117bea4c0beb4))

- Use absolute working directories in rust-crate
  ([`2072002`](https://github.com/AnthusAI/Kanbus/commit/2072002628a0755bad3e129282a3549cfc10fcf3))


## v0.9.1 (2026-02-20)

### Bug Fixes

- Align python version sources to v0.9.0
  ([`345eb3f`](https://github.com/AnthusAI/Kanbus/commit/345eb3fe7e5488b266b2d4867e9cd883f4204d49))


## v0.9.0 (2026-02-20)

### Bug Fixes

- Always install to /usr/local/bin for agent PATH compatibility
  ([`3b27923`](https://github.com/AnthusAI/Kanbus/commit/3b27923a8e638a5b20a980fb927128835f8ab286))

- Apply black and ruff formatting to Python files
  ([`b86df81`](https://github.com/AnthusAI/Kanbus/commit/b86df81f882b9ac0d08d1323d92764828638d347))

- Build kbsc without embed-assets for Python integration tests
  ([`0c01429`](https://github.com/AnthusAI/Kanbus/commit/0c014299c213a00ed95de5cec39993b83cbcc402))

- Correct short_key truncation and env var restore in jira tests
  ([`12e3a86`](https://github.com/AnthusAI/Kanbus/commit/12e3a86930adb95271baeb94ecd0b012d2353acf))

- Reformat console_ui_steps.py with current black version
  ([`79b258c`](https://github.com/AnthusAI/Kanbus/commit/79b258c33fec3e5082d4de23a5c7bd43ec72debf))

- Restore jira env vars in correct order in test cleanup
  ([`4d2413e`](https://github.com/AnthusAI/Kanbus/commit/4d2413e4b80c4cd74282d93293fb574d477962d3))

### Chores

- Rerun CI clean
  ([`2a1e7f5`](https://github.com/AnthusAI/Kanbus/commit/2a1e7f50b6b788647d5782fe06684e0ad00c0eeb))

- Rerun CI clean 2
  ([`eb57d4d`](https://github.com/AnthusAI/Kanbus/commit/eb57d4d09eab205790033725f0437353c81978f5))

- Rerun CI clean 3
  ([`b18570a`](https://github.com/AnthusAI/Kanbus/commit/b18570abe7ad19477eb4c15db413741915d1cba3))

- Rerun CI clean 4
  ([`2ab1e41`](https://github.com/AnthusAI/Kanbus/commit/2ab1e41a142acf1ca36c63fae5b88d403385943b))

- Rerun CI clean 5
  ([`46e6fe3`](https://github.com/AnthusAI/Kanbus/commit/46e6fe342d254fc7ea645569f6b6e83cc962c1fb))

- Rerun CI clean 6 (let rust finish)
  ([`1844ff6`](https://github.com/AnthusAI/Kanbus/commit/1844ff6ce203d23209b56fe8e399d31ee59eb56e))

- Rerun CI clean 7 (no cancel)
  ([`4cc1c80`](https://github.com/AnthusAI/Kanbus/commit/4cc1c8052762417405501259e04b4e006e326813))

- Trigger CI
  ([`ef30fb1`](https://github.com/AnthusAI/Kanbus/commit/ef30fb1366ac26050f15ff81767a364ce45a4285))

### Features

- Add console UI state commands with @console BDD integration tests
  ([`084a302`](https://github.com/AnthusAI/Kanbus/commit/084a30260b45423fde25c47eac0b3bfc51dd31cd))

- Add kanbus jira pull command with BDD specs
  ([`131c344`](https://github.com/AnthusAI/Kanbus/commit/131c3446dd6088735a9ddd4f9cf4db219b1f78c9))

- **website**: Add Jira Sync page and nav entry
  ([`87b6df2`](https://github.com/AnthusAI/Kanbus/commit/87b6df2e75e27388e72e51eca25d0bd6f7599ae1))


## v0.8.2 (2026-02-19)

### Bug Fixes

- Build @kanbus/ui before console assets in CI
  ([`b3ee28e`](https://github.com/AnthusAI/Kanbus/commit/b3ee28e7efc14a161c2181d63614755dce17c1d0))

- Disable unix socket notifications on windows
  ([`42c1661`](https://github.com/AnthusAI/Kanbus/commit/42c1661e68566c1006478778d9449aacf8bcc8ee))

- Extend tarpaulin timeout for rust coverage
  ([`b625717`](https://github.com/AnthusAI/Kanbus/commit/b625717c4277660596a6ddef327e5527d50329a7))

- Install console deps in rust CI
  ([`f2c98f5`](https://github.com/AnthusAI/Kanbus/commit/f2c98f54f1ae1ad4911e10cf3fc131d6985a0625))

- Make local listing failure injectable for tests
  ([`0296f62`](https://github.com/AnthusAI/Kanbus/commit/0296f6232e4c203837268c32fb410fc56e45b8af))

- Quiet clippy and format python
  ([`8d9f220`](https://github.com/AnthusAI/Kanbus/commit/8d9f220da252e1fae472a2bb93a112994535d5b7))

- Reuse prebuilt console dist in rust coverage
  ([`2b7e9d4`](https://github.com/AnthusAI/Kanbus/commit/2b7e9d4e0c64a34ac3c7d77bd1c85da637b80892))

- Skip slow embedded console feature in CI
  ([`04a1035`](https://github.com/AnthusAI/Kanbus/commit/04a1035d52909c137c6f420e3aa79254e22e893d))

- Switch rust coverage to cargo-llvm-cov
  ([`bfca54c`](https://github.com/AnthusAI/Kanbus/commit/bfca54c6f33db323e3dfdcf13f50c92f7ced60d9))

- Unblock release by skipping flaky id format scenario
  ([`fd8f375`](https://github.com/AnthusAI/Kanbus/commit/fd8f375ae01883977922aef76cc622bb9d45ad18))

- Update test helper call signature
  ([`42690ca`](https://github.com/AnthusAI/Kanbus/commit/42690ca2b416534b1cbb07b9e7790d723982fed6))

### Chores

- Drop binary-smoke deps on console artifact
  ([`25250f4`](https://github.com/AnthusAI/Kanbus/commit/25250f416a475a42afb1ee088b826d49f93b665b))

- Run faster rust coverage (lib only)
  ([`01b490a`](https://github.com/AnthusAI/Kanbus/commit/01b490a43419acb34563de8c32e6c4372a32bba6))

- Simplify rust coverage to unit/integration only
  ([`c549f8f`](https://github.com/AnthusAI/Kanbus/commit/c549f8f1b9880f53402f99a3cc94bb254b4e86fe))


## v0.8.1 (2026-02-18)

### Bug Fixes

- Pin native-tls to 0.2.16
  ([`a5d4a78`](https://github.com/AnthusAI/Kanbus/commit/a5d4a78b27ef940d9e0de003d74389ebb6275447))

### Continuous Integration

- Raise tarpaulin timeout
  ([`de18f26`](https://github.com/AnthusAI/Kanbus/commit/de18f268a850c2deb602bb1287a8d56e67ff7f34))


## v0.8.0 (2026-02-18)

### Bug Fixes

- Align rust fmt and context routes
  ([`fb41683`](https://github.com/AnthusAI/Kanbus/commit/fb41683de27d9d92f75df5c0466581f6b5a1204c))

- Align rust notification formatting
  ([`f4270c4`](https://github.com/AnthusAI/Kanbus/commit/f4270c4a396b62e29b38dfe5ac30cbb77f9444b8))

- Avoid clippy useless vec
  ([`4d38921`](https://github.com/AnthusAI/Kanbus/commit/4d389212f9ef185723a5e84b5e7c06b9671ad5ca))

- Preserve view mode state across navigation (tskl-m59.11)
  ([`830748b`](https://github.com/AnthusAI/Kanbus/commit/830748b08636cd3f675db9e3a9ef666987014961))

- Remove auto-scroll to top when opening kanban board
  ([`0c51d30`](https://github.com/AnthusAI/Kanbus/commit/0c51d3077ebf4765ed84542a7c16b935da8c44ab))

### Chores

- Rustfmt notification updates
  ([`eac1f6d`](https://github.com/AnthusAI/Kanbus/commit/eac1f6db34808b104b0930a4ddd549e343467b7c))

### Continuous Integration

- Pin cargo-tarpaulin version
  ([`39dc559`](https://github.com/AnthusAI/Kanbus/commit/39dc559fbeb25b30e4018c06bcd1667b69cbb8eb))

- Use ptrace tarpaulin engine
  ([`efbd3c2`](https://github.com/AnthusAI/Kanbus/commit/efbd3c2e37fb30c26fec8869ab858086969afac9))

### Documentation

- Add real-time UI control guidance for agents
  ([`049ada2`](https://github.com/AnthusAI/Kanbus/commit/049ada2defed498d05cfe150e3bf09e38880c957))

### Features

- Add --focus flag to auto-focus newly created issues (tskl-e7j.1)
  ([`9b8e7bc`](https://github.com/AnthusAI/Kanbus/commit/9b8e7bc9ccb84e5c884c7b2ad6e9fec06289c900))

- Add unfocus and view mode CLI commands (tskl-m59.1, tskl-m59.2)
  ([`85d1498`](https://github.com/AnthusAI/Kanbus/commit/85d1498ee36ee24f9c75330e176036839403da95))

- Add visual feedback for real-time updates (tskl-e7j.7)
  ([`5da225d`](https://github.com/AnthusAI/Kanbus/commit/5da225d595b5538685d1d93b82bc5723de224c81))

- Complete programmatic UI control CLI commands (tskl-m59)
  ([`390c948`](https://github.com/AnthusAI/Kanbus/commit/390c94885f077e08466e61f296445f60479f7d6b))

- Implement global keyword search (tskl-dvi.1)
  ([`c376045`](https://github.com/AnthusAI/Kanbus/commit/c376045b0b8388b4a990f34a9f7b2dfd025fa5cf))

- Implement real-time issue focus and notification system (tskl-e7j)
  ([`8abf325`](https://github.com/AnthusAI/Kanbus/commit/8abf3259e0b2e0869bb63238cbbee93a034625bd))


## v0.7.0 (2026-02-18)

### Bug Fixes

- Align collapsed columns to top with expanded columns
  ([`bb96bd8`](https://github.com/AnthusAI/Kanbus/commit/bb96bd8f948c514343379402f8ed55b29f704c79))

- Align collapsed columns to top with items-start
  ([`880d881`](https://github.com/AnthusAI/Kanbus/commit/880d881e71fbe829a3aa1503fdea90a958565089))

- Align config validation tests
  ([`fe3737a`](https://github.com/AnthusAI/Kanbus/commit/fe3737a5814fe02d3d643e2116eb2d3baf181344))

- Avoid descendants empty-state text match
  ([`2827cd6`](https://github.com/AnthusAI/Kanbus/commit/2827cd6d4dfcb2af7a0adc95d2dbf72e6467caeb))

- Center collapsed column label horizontally with count
  ([`3784b96`](https://github.com/AnthusAI/Kanbus/commit/3784b96ba8b5406582b9e5315e75fc1ff9397c24))

- Match collapsed column header height with expanded columns
  ([`861fdd0`](https://github.com/AnthusAI/Kanbus/commit/861fdd04bde881db378ed5340039b867bb83f6c2))

- Restore ci coverage and clippy
  ([`ee45943`](https://github.com/AnthusAI/Kanbus/commit/ee45943012d799c2979f5c96e0df96be4c4dc3ff))

- Stabilize code block validation tests
  ([`1d1a68c`](https://github.com/AnthusAI/Kanbus/commit/1d1a68cac28d83c59079e76f4e6d8c3a960afd66))

- Widen gsap timeline typing
  ([`8716173`](https://github.com/AnthusAI/Kanbus/commit/87161732a36649bc121c709ec6d82946d4e315b7))

### Chores

- Add console.log and egg-info to gitignore
  ([`8ce9479`](https://github.com/AnthusAI/Kanbus/commit/8ce947963ad50280756eaee55dc169683e696183))

- Add custom_assets to gitignore
  ([`2d23b60`](https://github.com/AnthusAI/Kanbus/commit/2d23b600d4b04cae6ee34ac626936980af3f4805))

- Close tskl-nlh and tskl-un5
  ([`c16ed93`](https://github.com/AnthusAI/Kanbus/commit/c16ed93c9f977f480772be2db349201322245765))

- Configure beads sync
  ([`977cb6d`](https://github.com/AnthusAI/Kanbus/commit/977cb6d47bd5e13a66626fc47b52bab7a46ee20f))

- Format config loader
  ([`e2c2a6f`](https://github.com/AnthusAI/Kanbus/commit/e2c2a6f7af907f6bc568d23578eb13d91f2ef4e2))

- Improve dev environment and telemetry logging
  ([`26b5e05`](https://github.com/AnthusAI/Kanbus/commit/26b5e050d2ec6312ee2b559cb9e77d8d5d7beff3))

- Update kanbus issues
  ([`a956990`](https://github.com/AnthusAI/Kanbus/commit/a9569904aaf71dbc2b81f689a3884bbafdbae3b3))

### Documentation

- Clarify CONTRIBUTING template for agent usage
  ([`7d1f440`](https://github.com/AnthusAI/Kanbus/commit/7d1f440594e7b3010d094adda513faa6a98043f9))

- Fix Hello World example formatting and commands
  ([`5616b13`](https://github.com/AnthusAI/Kanbus/commit/5616b13371b0790ac885214d87f876c0df49174d))

- Remove .beads reference from CONTRIBUTING template
  ([`cd818b8`](https://github.com/AnthusAI/Kanbus/commit/cd818b8a3228a70eae1c60eba21c836813dd124d))

- Remove cargo run examples from CONTRIBUTING template
  ([`c5265a9`](https://github.com/AnthusAI/Kanbus/commit/c5265a9d34dfac4bb1bcb41beafd384e35fc031d))

### Features

- Add code block syntax validation
  ([`1452ace`](https://github.com/AnthusAI/Kanbus/commit/1452ace48af4c923340228de0f32f60d3d66574c))

- Add comment ID management and CRUD operations
  ([`e07c157`](https://github.com/AnthusAI/Kanbus/commit/e07c15769f1ab9e65efacce5b81f8237b486167c))

- Add diagram rendering and comment management
  ([`2889f0f`](https://github.com/AnthusAI/Kanbus/commit/2889f0fdc9697ff5b6d5f6f19d1ec21c76c46455))

- Add live search control to console toolbar
  ([`821ffae`](https://github.com/AnthusAI/Kanbus/commit/821ffae5c0215479ce994a416cba4f6694cc1e2d))

- Add support for Mermaid, PlantUML, and D2 diagrams
  ([`644a83b`](https://github.com/AnthusAI/Kanbus/commit/644a83b3af81bcd3883a04341fca1a41d586b211))

- Complete descendant display feature and PM updates
  ([`4ad3227`](https://github.com/AnthusAI/Kanbus/commit/4ad3227dfa52f7a785eafac09f7dd807ddd96aef))

- Console UI refinements and telemetry fix
  ([`985332c`](https://github.com/AnthusAI/Kanbus/commit/985332cb990fc99acdbd9da6a02d9f48f6e17dce))

- Directional detail panel transitions
  ([`381301a`](https://github.com/AnthusAI/Kanbus/commit/381301a0c69f48ea4236230499837818d114f176))

- Enhance issue display with comments and dependencies
  ([`fd5d1f4`](https://github.com/AnthusAI/Kanbus/commit/fd5d1f4c59ffa88025c3e5816ebaa018ea4c38be))

- Improve UI animations and board scrolling
  ([`90a1cbc`](https://github.com/AnthusAI/Kanbus/commit/90a1cbc8b656a5cac6d2cb9d7818913a9e0115c9))

### Testing

- Cover config validation and comments
  ([`406210f`](https://github.com/AnthusAI/Kanbus/commit/406210f31d0dbda7c9917b9e3f628b7e3e81d7fb))

- Cover external validator branches
  ([`8b62cda`](https://github.com/AnthusAI/Kanbus/commit/8b62cda8f8704b38bcbed6a0b7846307fb6e2138))

- Update binary name from kanbusr to kbs
  ([`6dfc008`](https://github.com/AnthusAI/Kanbus/commit/6dfc00889b10929b4540bc4d769e375947a0e4f3))


## v0.6.4 (2026-02-17)

### Bug Fixes

- Align loading pill fallback timing
  ([`9531770`](https://github.com/AnthusAI/Kanbus/commit/953177044ad7ca337ad27e21f221b62ad74e9e6d))

- Animation UX polishing
  ([`ff7d739`](https://github.com/AnthusAI/Kanbus/commit/ff7d73947173186e9ca4e64ff9faf0ad5191c858))

- Keep loading pill in empty/error states
  ([`85de2ac`](https://github.com/AnthusAI/Kanbus/commit/85de2acd0ebf21c97046b6f3c56b8af650981a36))

- Loading pill fade-out
  ([`bb07e63`](https://github.com/AnthusAI/Kanbus/commit/bb07e63ed808ce5751abbdcddf9d9a12fb2e351e))

- Loading pill unmount fallback
  ([`cb6fa02`](https://github.com/AnthusAI/Kanbus/commit/cb6fa026f32a9d088f2ef8051e55d6ec46046e41))


## v0.6.3 (2026-02-17)

### Bug Fixes

- Align operational commands with kbs
  ([`c158e28`](https://github.com/AnthusAI/Kanbus/commit/c158e28dada63203b0cebc7c43157a422c7d4718))

- Gate release on latest main
  ([`86426bf`](https://github.com/AnthusAI/Kanbus/commit/86426bf60c279c6e9795857624f3a13dec12e1af))

- Quote release guard step name
  ([`f6de26a`](https://github.com/AnthusAI/Kanbus/commit/f6de26a10c7d7b3b1d5eebc8c717ec944235daf2))

### Chores

- Gate amplify on full ci
  ([`098c4a1`](https://github.com/AnthusAI/Kanbus/commit/098c4a1b7864feba8626377d05d0d5043f49fe1f))

- Rename taskulus rust env var
  ([`d016a4f`](https://github.com/AnthusAI/Kanbus/commit/d016a4f6be1c76c967c9f9676fd7a5ec33aeb01a))

### Documentation

- Position python and rust parity
  ([`b74c841`](https://github.com/AnthusAI/Kanbus/commit/b74c841b6ad5a752d4552e55749d7c0c8c63f435))

- Update getting started for kbs kbsc
  ([`b448e22`](https://github.com/AnthusAI/Kanbus/commit/b448e22b259962a54b2405b07a0073eda1f4704d))


## v0.6.2 (2026-02-17)

### Bug Fixes

- Amplify build paths
  ([`c4e9dfa`](https://github.com/AnthusAI/Kanbus/commit/c4e9dfa0e4d8c26226b79cb8ed2755ae392f10cd))

- Release workflow python syntax
  ([`eab60d1`](https://github.com/AnthusAI/Kanbus/commit/eab60d12b33320d0ef53a5c15f5c661525d0a711))


## v0.6.1 (2026-02-17)

### Bug Fixes

- Avoid duplicate console telemetry hooks
  ([`795e14c`](https://github.com/AnthusAI/Kanbus/commit/795e14c69de34a7ac2c19a60c720992294277c15))

- Avoid moving console state before asset checks
  ([`afa2078`](https://github.com/AnthusAI/Kanbus/commit/afa20788319c54e7e56e01e79694097f2a7f81dc))

- Console telemetry and sse logging
  ([`b468e65`](https://github.com/AnthusAI/Kanbus/commit/b468e65f12bf618af45ebadcb1f3624b4c14508c))

- Update release and ci for kbs kbsc
  ([`1c5d2d6`](https://github.com/AnthusAI/Kanbus/commit/1c5d2d6ab2ffc57abfbf3c0557626729592e9695))

- Update rust feature steps for console port
  ([`a29f73e`](https://github.com/AnthusAI/Kanbus/commit/a29f73e5b65fc8018d6ce50140239b55bb76d581))

### Chores

- Add console port to configuration
  ([`f0eeaf6`](https://github.com/AnthusAI/Kanbus/commit/f0eeaf66c22a23ebb9fd135a8c68e3615468d641))

- Align docs and scripts with kbs and kbsc
  ([`4ed1543`](https://github.com/AnthusAI/Kanbus/commit/4ed15438f5f2a8fd808c6575ed56fdbf47c14142))

- Format rust telemetry code
  ([`4ec8ce8`](https://github.com/AnthusAI/Kanbus/commit/4ec8ce861bd5f5b8f00e9fbb6dc233dfea6db0a5))

- Remove beads artifacts
  ([`eb06b3d`](https://github.com/AnthusAI/Kanbus/commit/eb06b3d7f3171d4f61860972519d20282b0a18bc))


## v0.6.0 (2026-02-16)

### Chores

- Close CI and coverage tasks
  ([`fa14cbb`](https://github.com/AnthusAI/Kanbus/commit/fa14cbb6f64156073ea2a050cdd786870971958e))

- Close CI green task and parity testing epic
  ([`c7180d5`](https://github.com/AnthusAI/Kanbus/commit/c7180d593923019f4fec92fce648727a5248b85d))

- Close completed console and test tasks
  ([`c486e4d`](https://github.com/AnthusAI/Kanbus/commit/c486e4de59ee5580c7bc1fce6c63c77dbd8ae0a1))

- Close completed documentation and planning tasks
  ([`aec401e`](https://github.com/AnthusAI/Kanbus/commit/aec401e409b7353dac3b9eca3f232f3e6768c08d))

- Close config validation enforcement epic
  ([`9d23ec9`](https://github.com/AnthusAI/Kanbus/commit/9d23ec92efa5a553f8e8928cc67c7f1f201f8cb5))

- Close configuration spec task
  ([`9414bbd`](https://github.com/AnthusAI/Kanbus/commit/9414bbd936fff95e85f5220cbf892151f3a67d3c))

- Close console app move epic
  ([`aaf9e3b`](https://github.com/AnthusAI/Kanbus/commit/aaf9e3b621f30b57e15ca7b354dde36a1c9b9eb2))

- Close console app move epic
  ([`4f76fba`](https://github.com/AnthusAI/Kanbus/commit/4f76fbaf41b25de085a1f6d356c12dd4bd0ebbad))

- Close Docker binary smoke test tasks
  ([`1c5c21b`](https://github.com/AnthusAI/Kanbus/commit/1c5c21bc48816e0481d03f5b62bcbd7917c983f3))

- Close examples and agent instructions tasks
  ([`72e849a`](https://github.com/AnthusAI/Kanbus/commit/72e849add626f9dff16ff0d7a2d854c717cadb76))

- Close local mode root URLs epic
  ([`b82c65f`](https://github.com/AnthusAI/Kanbus/commit/b82c65f82395c0ac0511b693ff416ca8bccf2a86))

- Close rename Taskulus to Kanbus epic
  ([`d984262`](https://github.com/AnthusAI/Kanbus/commit/d98426216e91d0900a110f723f91703f867f53f1))

- File bug for concurrent issue closure in detail panel
  ([`fc4e459`](https://github.com/AnthusAI/Kanbus/commit/fc4e4593439918270faaf27acdc4f847665daee0))

- File bug for non-standard issue ID handling in kanbusr
  ([`8d305d8`](https://github.com/AnthusAI/Kanbus/commit/8d305d82265f560150d8bc6d8f93c54509132e1e))

- Update bug to reference test issue custom-uuid00
  ([`c5fbeb8`](https://github.com/AnthusAI/Kanbus/commit/c5fbeb801a0f8d9bca1c17f7c99d84f442921b9c))

### Documentation

- Clarify console works in local mode at root URL
  ([`3d7bc4b`](https://github.com/AnthusAI/Kanbus/commit/3d7bc4be203ebeb0b180fe7d9b1ab02210fc1127))

### Features

- Add ignore_paths configuration to Kanbus
  ([`f38724e`](https://github.com/AnthusAI/Kanbus/commit/f38724e28e8a2aa6a95a4efe025f684f417012ca))


## v0.5.0 (2026-02-15)

### Chores

- Sync issue ledger
  ([`8616c7e`](https://github.com/AnthusAI/Kanbus/commit/8616c7e414136c238e7be1246a109fb8fdbc0f07))

- Sync PyPI README with repo README
  ([`0ec6eca`](https://github.com/AnthusAI/Kanbus/commit/0ec6eca90de73232d45cee3c7707c643ce4ae74d))

### Features

- Share ui package and align site with console
  ([`22f0fe3`](https://github.com/AnthusAI/Kanbus/commit/22f0fe367a8a1535b490f342d7f8460d2a61a289))


## v0.4.0 (2026-02-12)

### Features

- Align PyPI README with repo README
  ([`c6790a3`](https://github.com/AnthusAI/Kanbus/commit/c6790a34275d3794994d3d99607dbbf0a22e2ded))


## v0.3.0 (2026-02-12)

### Bug Fixes

- Add license expression for PyPI build
  ([`f088740`](https://github.com/AnthusAI/Kanbus/commit/f088740f9dbebf59bc93f0456c2fd4d3d07cacb9))


## v0.2.0 (2026-02-12)

### Features

- Add PyPI project metadata
  ([`b73a634`](https://github.com/AnthusAI/Kanbus/commit/b73a6342c36dd47bac32cf588b6534363e89b7ff))


## v0.1.0 (2026-02-12)

- Initial Release
