# Work and food after the joinery closes

In Village 53, Alan 41 was a carpenter. With a merchant offering one coin per board, two boards would pay one wage and leave nothing for timber. Alan never got a paid batch. In [M105](town.md), Alan died on day seven with 174 loaves on sale and no money.

Two rules made the situation worse. Town workers skipped the village routines that let people share food and ask for help. A failed application also stopped a worker from looking for a one-coin market job for a day. Those jobs are scarce. The treasury can fund at most one per three-hour interval across the entire village.

## What changed for Alan?

We replayed the same 60 days with the same 49 residents. In every row the merchant offered one coin per board.

|Rules in Village 53|Alan’s market jobs|Alan’s paid batches|Alan at day 60|Village deaths|
|---|---:|---:|---|---:|
|M105|0|0|Died|8|
|Community routines only|37|7|Alive|4|
|Separate market search only|0|0|Died|9|
|Both changes|52|0|Alive|5|

With both changes, Alan earned 52 coins through day labour. He still had 254 turns with hunger of at least 100 and no bread in his bag. Counting turns measures decisions under stress. It cannot tell us how many hours he went hungry.

Agnes 5 and Hugh 38 survived the original run and died with both changes. Matilda 8, Peter 23 and Agnes 33 died in both. Seven business closures occurred with both changes, up from two. We need individual histories to tell which jobs, loans or meals made a difference.

## Did this hold up elsewhere?

[Compare villages](https://zackharley.github.io/living-village/#support) · [Download all 120 results](../results/m106/linked.csv)

Each column counts deaths over 60 days in ten villages of 49 residents each. We reuse the same ten populations in every column. The last column starts at six coins per board and switches to one after ten days.

|Rules|One coin|Six coins|Price cut|Total deaths|Total closures|
|---|---:|---:|---:|---:|---:|
|0 · M105|13|4|6|23|43|
|1 · Community only|6|3|4|13|45|
|2 · Separate search only|15|4|5|24|40|
|3 · Both|7|3|4|14|63|

Community routines account for the clearest improvement in this sample. Separating the searches preserves the option to try for work. It creates no extra shifts. With both changes, 12 of the 14 deaths came from Village 53 across the three prices. We cannot generalize from this small group or isolate the effect of family support from the other community rules.

## What runs together

Town workers settle due batches before making new social decisions. They can use household stores, seek help from someone nearby, borrow, pass on warnings, pursue food leads, complain and receive relief. Family members can cover the exact shortfall at the market when present together. Public relief purchases and household shopping both credit a selling tenant. Job applicants still need remembered evidence. An independent timer lets a poor worker visit the market without knowing whether someone else already took the job.

The town retains its own staffing, practice, materials and payroll. The older cart, plane permission, automatic hiring and separate apprenticeship shift planner would compete for those same inputs or positions and remain separate. Public occupations still use village funds. A person’s original occupation can differ from their employer. The legacy scenarios and older saves retain their original rules.

## Reproduction and limits

Run `cargo run --release --locked --example town -- --linked`. The program checks world invariants, cash and twelve goods at each daily boundary. The edition checks control totals against the M105 archive. The Tenancy model checks a simplified independent market attempt after rejection. It offers no guarantee that a job or bread is available.

In the CSV, town, premium and shock identify the three prices above. Labour counts paid market jobs, pantry counts draws, loans counts issues, family_coins counts transferred coins, aid counts relief distributions and shifts counts paid business batches. The person41 columns track the same index within each seed. Index 41 is Alan only in the Village 53 comparison here. The dead column lists people by display name.

Next, follow the same families through refusals, relief and debt in Village 53. Check why closures increased before changing business reserves or adding new jobs.
