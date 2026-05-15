# [Title placeholder]

## Abstract

Screen readers do not read the "screen" _per se_, rather, they read a semantic application state snapshot called the **accessibility tree**.
During development of a modern alternative screen reader for the Linux operating system, the authors found deeper problems with both the fractured implementations of the accessibility APIs, but also a lack of theoretical framing around consistency modelling for AT APIs in distributing the accessibility tree.
We performed basic testing (what is the formal word for this?) scripts designed not only to find the real-world issues with AT-SPI2, but also find the deeper issues involving lack of ordering guarantee in the transport layer (DBus should fit here?) and inadequacy of consistency models defined in the application layer (AT-SPI2).
These identified issues make screen reader debugging and testing non-deterministic and subject to combinatorial explosion (as in, the need to test exhaustively in a non-DT env. causes too many possibilities to ever hope to test them all?).
This paper specifies the testing framework, consistency and atomicity issues, and calls for greater consistency modelling in AT-APIs.

## [Introduction: hook, why a screen reader is slow for an unexpected reason, and what this paper is]

Screen reader users do not have the same reliability that sighted users do of their computers.
This is not just due to inaccessible content or applications, but even if those are written with strict compliance to all platform API standards and follow all best practices at every level—the platform API simply does not have enough TODO...

In this paper, we will discuss AT-SPI2, the platform accessibility API on \*nix systems and its defeciencies from this perspective of state replication, and parity of features.

TODO: turn into a formal paragraph; when an application freezes, blind people can not interact with an application _at all_ (with the program frozen, it can not respond to AT state requests) whereas the last rendered visual frame of the application stays there until the user is able to inspect the application even if it is busy doing other things.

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

### [Sub: sparse interfaces]

Sparse interfaces like spreadsheet applications do not have special considerations and therefore it is very difficult to design ATs around their usage.
When an AT queries something like the number of children of a table, it exposes _every possible cell_, not just the visually on-screen ones.
This means that millions of elements get shared all at once, causing application, and even complete system, crashes due to memory overuse.
This was fixed by simply rejecting a request for children elements of the spreadsheet table—hardly a solution to the fundamental problem.

An API which can handle sparse interfaces with an underlying state plus overlay would solve these problems.
For example, the API could expose a table with a given number of columns/rows, with row/column associated content at the end of the table definition.

(xref. https://listarchives.libreoffice.org/global/accessibility/msg01148.html)

### [Sub: event ordering and asynchronous signals]

Since the screen reader does not necessarily have a full view of the accessibility tree at any given time, follow-up requests for data are often made after an initial event fires.
For example, a text-changed event in an ARIA-live region should make the screen reader say that text out loud (and if the aria-atomic attribute is used, then the screen reader should announce the entire text body).
So an event comes in:

0. The screen reader has no context about the content of the item. The content of the element is "hello"; the element is both aria-live and aria-atomic.
1. Text changed event is sent (insert " world").
2. The screen reader needs to check whether this is an aria-live region, and whether there is additional text in case of an aria-atomic region. It requests this information from the application.
3. The application removes the element.
4. The response from the application states "no element with this ID found".

In this case, a text event on a particular region that should have been announced will not be.
The user outcome is _inability to trust their screen reader will always do the right thing if timing is tight_.
This doesn't just affect the user, but it extends beyond their realm into the developer realm; the developers have no reliable method of determining the state of the application they need to respond to.
Depending on the order of operations 3 and 4, maybe the screen reader does get a proper response from the application, maybe it doesn't.

This is in contrast to sighted users of a computer: while something which is on screen for one frame, then removed before they can response, is possible—they _are still able to see the frame once before it disappears_; AT users, in general, do not have this feature.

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

The fundamental issue AT APIs are trying to solve is giving an assistive technology is allowing software  _other than visual interfaces_ to read, understand, and execute actions on a UI's state.
In distributed systems terms, AT APIs are a replication channel co-ordinating both 1) a _projected view_ of a UI's state in a standardized format and 2) a _write-only_ channel for requests to modify UI state.
Without this specific model designed for specifically, the APIs are designed in such a way as to ignore what they really are: distributed state coordination.
(Idk how to cite this exactly, but I've got 5 close friends in the industry who have validated this): most AT APIs come out of the traditions of UI event loops: event tick, send new state changes to the AT, and deal with any incoming requests made by the AT.
This was done at a time before multi-processing was common for household computers and before asynchronous code was widespread—leading to what we say today.

(~1 page)

## [What screen-reader research is missing: workload analysis, P99+ latency, qualitative work on user behavior at the tail]

Latency-variable user behaviour studies (problem) as well as its solutions via studies on empirical workload and performance analysis have seldom been done in the area of screen readers (or ATs in general for that matter).
Few studies, if any, consider the screen reader as a _system_ the way that _web servers_, _databases_, _networks_, or _kernel schedules_ are—whereby researchers can measure, understand, and develop optimized protocols and storage formats for their specific use case.
Anecdotally, accessibility researchers often find the problem of little interest—it doesn't expose anything new _about accessibility_, it's a systems problem;
systems and software engineering researchers are detached for a similar reason: due to the extremely small community of people it affects in comparison to web servers, databases or kernel schedulers, it's not worth their time.

All the studies that have been done _in other fields_ for other software systems continue to be under-explored in the accessibility space.
For those who have the technical skills, there are studies which would bring much needed technical scrutiny to a section of software often written by volunteers who don't have the same technical knowledge and skillsets needed to actualize this data.

(~0.5 to 0.75 page, framed as a call to the community)

## [Reflection / conclusion: what an AT API would have to provide, hackathon as informal diary study if that material is in scope]

Future accessibility APIs must consider three strategies that would mitigate the issues mentioned in this paper:

- Atomicity: events whose logical structure are related should be sent in groups. (e.g., a text change notification for a child, along with the child node insertion; TODO on whether that is the right frame for atomicity?? very fine line re: consistency)
- Consistency: if between two events, there is an invalid state of the accessibility tree exposed to an AT, group them together. All valid states, with any valid event, must lead to another valid state.
- Sparse: handle sparse interfaces with overlay data. This allows applications like spreadsheet editors, or partial infill of large documents to occur without causing consistency issues.
- TODO: replayable/transactional for debugging; _known good, even if previous_ state.

An AT API that handles these concepts would unlock not just better subjective experiences for AT users but also _verification of reliability_ for screen readers as human-in-the-loop systems.
It also opens the possibility of network-transparent ATs, including accessible screen sharing—with the current model, there simply is no way for a consistent view of the accessibility tree to be transmitted _within the same computer_, forget across the network.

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
