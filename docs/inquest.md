# Why Peter’s household went hungry

[Inspect residents and firms](https://zackharley.github.io/living-village/#inquest) · [Raw turn summaries](../results/m107/inquest.jsonl) · [M106 comparison](support.md)

## Three people depended on the same trade

Peter 23 headed a household with Matilda 8, his dependent, and Hugh 38, a relative. Peter started with three coins, Matilda two and Hugh one. All three were carpenters.

Village 53 had 13 carpenters with just 18 coins between them. The other nine villages each had five to seven carpenters. Even the poorest of those groups had 24 coins. A medium joinery can employ four people at most. The starting occupation generator assigns jobs without checking local vacancies, then the world runs for 180 days before we start the comparison. Both the occupational mix and savings are worth investigating.

At one coin per board the joinery could not pay for timber after wages. Peter ate twice. On each of 31 attempts to earn a coin at the market, someone else had already claimed the job for that three-hour period. He made 44 requests for bread through the local sharing system. He died on day 8, more than six days after his last meal. The market held 168 loaves at one coin apiece. Peter had no money.

|Resident|Market jobs|Paid business batches|Meals|Day of death|
|---|---:|---:|---:|---:|
|Peter 23|0|0|2|8|
|Hugh 38|3|0|6|12|
|Matilda 8|14|0|21|31|
|Agnes 5, a lodger|11|0|18|32|
|Agnes 33, another lodger|23|0|37|53|

At six coins per board the joinery stayed open. Peter and Matilda still received no business shifts and died on days 23 and 22 respectively. Hugh survived. Agnes 33 died on day 33. Better demand alone could not reach everyone. The evidence cannot isolate the effects of household ties, starting wealth and the order in which workers arrived.

## What happened at the last turn?

Across 30 integrated runs, all 14 fatal turns recorded starvation damage. All 14 workers were carpenters by starting occupation and had completed zero paid business batches. Their 1,449 unsuccessful low-cash market searches all followed another worker taking that interval’s job. On 6,562 of 6,755 turns with hunger at least 100 and no carried food they could not afford bread. The market had bread on every one of those turns. These counts describe the people who died, with repeated observations of the same individuals.

Twelve had no coins at death. Two cases need separate review.

- After the board price fell in Village 53, Hugh 38 took a market job on day 47. An hour later, he had one coin. The market held 148 loaves at one coin each.
- In Village 5 at one coin per board, Thomas took a market job on day 30. An hour later, he had one coin and there were 171 loaves for sale.

The engine pays at the start of the hour. The worker must wait for the next turn to shop. Starvation damage runs before shopping and killed both workers. Dying before help arrives is plausible. Whether the fixed turn order should prevent an emergency purchase is unresolved. Neither case proves that a different order would save the person for the entire run.

## Where the extra closures came from

|Closures across 30 runs per version|M105|M106|
|---|---:|---:|
|Joineries|20|20|
|Bakeries after one round of bills|9|26|
|Bakeries after more rounds|14|17|
|Total|43|63|

Four extra closures occurred at one coin throughout, sixteen after the price cut and none at six coins throughout. The largest increases after a cut were six each in Villages 0 and 4. Counts include successive tenants using the same building.

John 27 opened a bakery in Village 53 with 15 coins after conversion. Overhead and rent cost seven, ingredients four and wages four. John made 26 loaves and sold three. By day 8 the bakery had three coins, 23 unsold loaves and a seven-coin bill. While both bakeries had stock and John had the smaller pile, the other bakery received credit for at least 62 sales.

The market credits each purchase to the largest outstanding consignment. Every one of the 43 integrated bakery closures had insufficient cash for the next bill, unsold bread and a rival receiving sales while holding more bread. Together those businesses left 953 loaves unsold. For each bakery, the smaller of remaining stock and observed rival sales was at least the cash gap in one-coin loaves. Moving four sales to John would cover one bill holding everything else fixed. A live change would also alter the rival’s finances and later decisions. The totals locate the failures but cannot establish how many closures a different sales rule would prevent.

## Decisions for future reviews

|Disposition|What to keep or investigate|Reason|
|---|---|---|
|Keep|Finite positions, real payroll and the possibility of insolvency|A job requires a funded place. A tenant can lose money and leave.|
|Keep|Food insecurity and death even with food on sale|Access depends on wages, savings and local support. A death warrants a trace before we accept its cause.|
|Documented simplification|One market job per three-hour interval, first arrival wins|Cheap deterministic resolution. Check whether fixed retry times repeatedly exclude the same residents.|
|Investigate|Starting trades and poverty after 180 days|Thirteen carpenters in one village may reflect the generator or limited paths into other trades.|
|Investigate|One-hour commitments before emergency shopping|Compare interruption and payment timing with the existing rule while preserving the cost of work.|
|Investigate|Largest consignment receives the sale and a new firm starts with 15 coins|Vary allocation and opening capital independently. Track displaced losses, unsold stock and worker income.|
|Corrected reporting|Earlier jobs counted in the M106 labour column|The archived totals include 1,050 prior jobs per 30 runs. During the study M105 paid 7,196 market jobs and M106 paid 6,599. Alan’s 52 jobs in Village 53 were all within the trial.|

No economic rule changed in M107. Retain these runs as evidence. A lower death count or fewer closures alone cannot justify a rule change.

## Reproduction

Run `cargo run --release --locked --example inquest > results/m107/inquest.jsonl`. The passive observer runs ten seeds, three prices and two versions for 60 days each, with 49 residents and an idle player. Each JSON line contains one run. Rules 0 and 3 match M105 and M106. The town, premium and shock offers are one, six, and six falling to one after ten days. Day one starts at elapsed minute zero. A person’s number identifies them only within that seed.

Trace times are elapsed minutes. Cash, carried bread, price, previous action and stock at death are meaningful for fatalities only. Hungry counts pre-turn observations. Requests count local bread requests, including refusals. Labour excludes prehistory. Shifts cover town firms, excluding public occupations. Rival sales count visible declines in a larger rival consignment on turns where bread stock fell while both had stock, excluding closure turns. A decline can undercount sales when output also arrives.

The observer checks daily world invariants, labour deltas and each closing cash account. The edition compares named deaths, shifts, lifetime market jobs and closures against the M106 archive. These are executable historical checks. The finite models do not establish economic plausibility.
