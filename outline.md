# [Title placeholder]

## Abstract

Screen readers do not read the "screen" _per se_, rather, they read a semantic application state snapshot called the **accessibility tree**.
During development of a modern alternative screen reader for the Linux operating system, the authors found deeper problems with both the fractured implementations of the accessibility APIs, but also a lack of theoretical framing around consistency modelling for AT APIs in distributing the accessibility tree.
We performed basic testing (what is the formal word for this?) scripts designed not only to find the real-world issues with AT-SPI2, but also find the deeper issues involving lack of ordering guarantee in the transport layer (DBus should fit here?) and inadequacy of consistency models defined in the application layer (AT-SPI2).
These identified issues make screen reader debugging and testing non-deterministic and subject to combinatorial explosion (as in, the need to test exhaustively in a non-DT env. causes too many possibilities to ever hope to test them all?).
This paper specifies the testing framework, consistency and atomicity issues, and calls for greater consistency modelling in AT-APIs.

## [Introduction: hook, why a screen reader is slow for an unexpected reason, and what this paper is]

(~0.75 to 1 page)

## Background

**Accessibility trees** are semantic representation of GUIs that allows screen readers to determine the relationship between objects, their roles, and any contained data, like text.
**AT-SPI** is an open-source accessibility API that allows screen readers and applications to communicate about the state of the accessibility tree.
**Application** in this paper refer to any graphical application which also communicates its semantic structure through AT-SPI; this may also be referenced as the/a "producer".
**Consistency**, borrowed from distributed systems, means that all nodes (like screen readers, applications) have _the same view_ of the underlying data.
**Atomicity**, also borrowed from distributed systems, refers to a series of operations which are "indivisible" and can not be broken down into smaller steps.

(~0.5 page)

## [The Odilia experience: first-person narrative of starting the project, the speed hypothesis, the discovery that the work was waiting, the move to caching]

(~1.5 to 2 pages, longest narrative section)

(H for Hoyem)
In 2021, H was an AT user who uses system zoom on mobile, large-text settings on Desktop, and would like to use navigation aids on his laptop.
While attempting to use Orca's navigation capabilities, without speech, H found that there was a new, significant latency increase on his machine.
H decided that it was time for a "better" screen reader on Linux; as a software developer by trade, he started working on a new screen reader: Odilia.
His initial intuition was that: a) most of the latency was caused by increased CPU utilization on the screen reader's part, b) that most of this overhead could be diminished by instead writing a screen reader in a performance-first language, and c) that it would take a couple weekends.

### [Sub: the original hypothesis (compiled language fixes it)]

After the initial excitement wore off, and some time learning how the DBus IPC system worked, H was left with a very basic screen reader: it could read whatever he focused on.
And in only a few hundred lines of code.
Then, he tried adding the functionality he really wanted in the first place: structural navigation aids: jumping forward/backward by heading, button, form field, or figure.
He wrote a DFS traversal algorithm, and thought that for once his DSA class had come in handy.
To his surprise, it took almost the exact same amount of time to complete the traversal, "computers can do billions of operations per second" he thought, so "why is traversing a few hundred nodes taking so long?"
Then, he started profiling.

(~0.5 page)

### [Sub: what the profiling actually showed]

While profiling, H found that the vast majority of the time used by the screen reader was in waiting for the application to respond to its requests.
His DFS algorithm was correct, but the latency of a round-trip IPC call from the client (screen reader) to the server (application) added up quickly.
Across a small page, he was still getting latencies above one second, and it was even longer when there was not any of the given role in the tree, as that required an exhaustive search of the entire tree, taking over 10 seconds on larger pages.
As a CS student, H knew what this meant, that since round-trip reads were slow, he needed a cache.

(~0.5 page)

### [Sub: caching as the obvious next move, and why it broke]

H started by caching a very simple set of attributes for each node in the accessibility tree.
First, cache the parent, children, and role.
That way, the screen reader could retain these attributes in memory, allowing for fast traversal.
This started great, and showed promising results; H could no longer obviously tell what the latency was, because it was (in general) very fast.
But other issues began to surface: they seemed random at first, but over time a pattern emerged that made further work on the screen reader much more difficult.

(~0.5 to 1 page)

## [Failure modes we observed: the concrete bugs, one subsection per class]

(~1.5 to 2 pages total)

### [Sub: event ordering and asynchronous signals]

(~0.5 page)

### [Sub: ID reuse and ghost deletes]

TODO.

Does not violate a property directly, but due to the data projection, the client may not even know if it is the same node or not, causing at best a cache invalidation followed by a full read.
TODO: look into if this might be mitigated by NewAccessible/OldAccessible events.
(~0.25 to 0.5 page)

### [Sub: sentinel index values from inside the browser pipeline]

TODO.

This violates consistency, since presumably the application is able to delete the correct node on its own side, but the event has no information about its index or ID.
(~0.25 page)

### [Sub: text and child interleaving via OBJECT_REPLACEMENT_CHARACTER]

TODO.

This violates both atomicity and consistency:

1. Because during the time between the two events, the screen reader has an incomplete view of the underlying accessibility tree.
2. Because the two events are intrinsically linked and to hold consistency, must be brought together into a singe, atomic event.

(~0.5 page, the strongest example, possibly worth promoting earlier)

## [Reframing: AT-SPI as a replication channel, named in distributed-systems vocabulary]

(~1 page)

## [What screen-reader research is missing: workload analysis, P99+ latency, qualitative work on user behavior at the tail]

(~0.5 to 0.75 page, framed as a call to the community)

## [Reflection / conclusion: what an AT API would have to provide, hackathon as informal diary study if that material is in scope]

(~0.5 page)

## [References]

(not counted toward page budget under ACM template)

## [Ack]

- Alber Tonia (Odilia developer)
- Luuk var der Duim (`atspi` performance developer)
- Ed Summers (Invitation to the GH hackathon)
- Jen Mankoff (document review)

---

Total target: 6 to 8 pages in the ACM ASSETS template, references not included.
