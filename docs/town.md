# M91–M105 · Who took over Thomas’s workshop?

[Open Market Street](https://zackharley.github.io/living-village/#town) · [Daily accounts](../results/m105/town.csv) · [Final hungry turns](../results/m105/deaths.csv) · [Business definitions](../data/town.json)

## One building, six bakers in charge

Thomas managed a village-owned joinery in Village 7. A merchant would pay two coins for two boards. The carpenter alone cost two coins per batch. Timber made the deal a loss. The joinery shut after three unfavourable reviews, including the opening review. Two days into the experiment the building stood empty.

Edith 27 rented the property for one coin a day. She paid 12 coins to convert the joinery into a bakery and supplied 15 coins of working capital. Two days of building work followed. On day eight, Alan 9 held a position. The bakery’s first completed trading day brought in seven coins. Materials consumed cost four, wages four, overhead six and rent one. That left a loss of eight. Edith had three coins in the till at our next snapshot. Cash includes the new day’s spending.

By day ten the till was empty. John 30 had taken over by day eleven. The property retained its bakery fittings. John needed starting cash and rent but paid no conversion cost. Alan 10, Rose 17, Alan 12 and Hugh 41 followed. On day 60 Hugh had 643 coins and employed Edith 24 and Agnes 37. Over the previous seven completed trading days the bakery took in 343 coins, spent 44 on ingredients consumed, 44 on labour, 42 on overhead and seven on rent. Profit was 206 coins.

With a standing six-coin offer per board the joinery stayed open. When we cut that offer to one coin after ten days, Alan 10 leased the property for baking. The building was undergoing conversion at the day 13 snapshot. We never instruct a particular person to rent it.

## Forty replays, 49 residents each

We repeated ten openings for 60 days under each rule set. The same residents recur in each comparison. Woodland replenishment is 20 per day. The M90 control repeats the ordinary opening and checks day 30 and 60 against the archived study.

| Opening | Deaths out of 490 | Meals | Loaves made | Boards | Former workshops used for baking on day 60 |
|---|---:|---:|---:|---:|---:|
| M90, one coin |0|58,627|60,473|0|Fixed buildings|
| Town, one coin |13|54,732|51,624|0|10|
| Town, six coins |4|57,693|53,828|19,162|0|
| Town, six then one |6|57,008|53,909|3,428|10|

The ten one-coin runs recorded 24 business closures and spent 120 coins on conversions. Outside buyers still take unlimited board exports. The only alternative trade in the main experiment is baking, so the high conversion rate tells us little about a town with a wider range of opportunities.

## What looks wrong

All 23 deaths across the three new scenarios involved residents listed as carpenters. These are repeated worlds. In Village 53 alone, eight died in the one-coin run. Alan 41 died on day seven with no coins, no carried loaf and 174 loaves on sale for one coin each. All 160 recorded turns in which Alan was hungry and carried no bread during the preceding week had bread available at a price he couldn't afford. No completed enterprise shift appears in his record.

Two of the 23 residents had enough money at the final snapshot. Rose 26 in Village 53 had one coin on day ten, but could not afford bread on 173 of 175 hungry turns. The damage check precedes the next action. Money acquired late does not guarantee time to buy and eat.

The town routine replaces the usual economic decision loop after immediate safety responses. Other occupations can still work their original public jobs. Displaced carpenters and bakers depend on posted positions or limited market labour. The older household, relief, career switching and side-work routines do not all run here. These comparisons cannot isolate a mortality effect of capacity limits. The three-review closure rule and a start-up budget covering very few batches encourage rapid business turnover. Both deserve sensitivity tests before promoting this scenario to the default game.

## M91–M94 · Evidence and access

In M90 the market board queried live funding and available inputs, the firm looked up current stock and standing bids, and occupational adaptation could inspect other jobs’ stocks. The old system allowed 19 distinct bread producers in a single elapsed day in Village 7. That count measures people producing, not people using the same equipment simultaneously.

The new decision functions accept personal state, observations or copies of authorized records. A market visit can supply a dated vacancy. A local conversation can pass it on once without refreshing its date. A report starts at 60% confidence, retains 30% after one day and expires after four. A direct notice starts at 100%. Signed terms persist until the worker receives evidence otherwise. Actual admission checks the current tenant, hours, funding, resources and capacity. A stale notice can lead to a failed visit. F3 shows the resident’s latest intention, source, confidence and result separately from the debug accounts.

Managers inspect their own accounts daily. Only the manager or owner can retrieve a register through the records interface. Cash can change before the next copy. The daily inspection reconstructs missing records. Market quotes are public, and entrepreneurs at market can inspect vacancy terms. The engine still reads authoritative state for publication, access checks, settlement, physical effects and legacy routines. We have tested the boundary for these new decisions. We have no whole-engine guarantee of knowledge isolation.

## M95–M100 · Operating a business

The configuration maps openings to a business, site and size by zero-based index. Small, medium and large properties support 2, 4 and 8 positions, 50, 150 and 400 input units and base overhead of 2, 5 and 12 coins a day. Both experimental buildings are medium. A business supplies its hours, duration, wage, inputs, product, yield, overhead percentage, size requirement, conversion terms and visual style. The [isolated chandler](../data/test-chandler.json) uses wool as a simplified input for an existing candle good. It exercises ordinary staffing, purchasing, production, sales and closure without a special candle rule. New goods and artwork still need registration.

Daily production targets depend on expected orders, unsold stock and affordable batches. Local demand uses a target of five units per inhabitant less displayed inventory. Competing orders get priority by estimated margin per unit and settle at posted prices. This differs from the M90 second-price experiment. Positions can grow daily and contract at weekly review. The first eligible arrivals can fill open positions. Contracts persist across batches. A funded assignment occupies a worker for its configured duration. Only a completed ticket pays. An inexperienced worker produces one fewer unit until reaching 12 practice points. The town does not yet combine this simplified learning rule with the earlier apprenticeship system.

Income equals sales less materials consumed, wages, overhead and rent. Cash flow deducts purchases instead of consumption. Input inventory carries weighted-average cost with integer rounding left in remaining stock. Unsold output stays at market. The seller with the most outstanding units receives the next local sale. Remaining goods pass to public stock on closure. Operating history keeps 30 completed days, current activity and lifetime totals while the firm exists. The town keeps aggregate totals and the latest 64 changes with omission counts.

## M101–M105 · Property and presentation

A property retains its owner, size, fittings and identity through changes of tenant. Owners can transfer title through a checked transition. The experiment starts with village ownership. A prospective tenant weighs a dated public proposal against personal funds and a trait-dependent payback horizon. A successful lease rechecks location, generation, balance and terms. Rent goes to the owner. Overhead and conversions are tracked external expenditures. Conversion time and cost apply when changing trade. Remaining cash returns to the enterprise owner on closure. There is no real estate price negotiation or simulated construction crew.

The Observer changes the Market Street interior, window boards, scaffolding, oven, counter and chimney while preserving the walls, door and collision footprint. Other properties do not have their own bespoke Godot transformations yet. Escape offers opening snapshots in Village 7. They advance the real simulation by elapsed days before handing control to the player.

## Reproduce

Run `cargo run --release --locked --example town` and repeat with `-- --deaths`. The daily driver checks money, twelve goods and staffing bounds. Each row covers the village, with site, manager, staff, cash and seven-day accounts specific to the former joinery. Worker counts measure distinct producers over the last 24 hours. Most production totals are cumulative. Death records sample the last scheduled turn before death and turns with hunger at least 100 and no carried bread over the preceding week.

The bounded Tenancy model checks capacity, exclusion during conversion and preservation of an intended trip across hidden changes. Rust tests separately cover paired decisions, stale information, record access, payment, conversion, history and save continuity. Neither establishes that the forecasts or management decisions are optimal.
