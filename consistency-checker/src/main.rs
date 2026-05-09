use atspi::{
    CacheEvents, ObjectEvents, Operation, connection::set_session_accessibility, events::Event,
    proxy::accessible::ObjectRefExt,
};
use std::time::{Duration, Instant};
use tokio_stream::StreamExt;
use zbus::Connection;

/*
Experiment 1: Can basic event stream processing cause synchronization issues with screen readers?

We observe the AT-SPI event stream (push-based, asynchronous),
and for each event, we immediately issue a synchronous query
(pull-based, RPC over D-Bus) to validate that the system state
matches the event we just received.

If the system were consistent (in a transactional / snapshot sense), then:

- After a "children-changed:add" event,
  the parent `item` field should be queryable, AND
  the added object (`child` field) should appear in the parent's children list.
- After a "children-changed:remove" event,
  the parent `item`` field should be queryable, AND
  the removed object (`child` field) should NOT appear in the parent's children list.

In practice, we can observe violations of these expectations.

Thus, the client (screen reader) can observe a state that cannot be
explained as a single coherent point-in-time view.

This program attempts to discover such cases.
*/

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let atspi = atspi::AccessibilityConnection::new().await?;
    set_session_accessibility(true).await?;
    // children changed events
    atspi.register_event::<ObjectEvents>().await?;
    // cache events: object added/removed
    // some apps simply do not implement these signals
    atspi.register_event::<CacheEvents>().await?;

    let events = atspi.event_stream();
    tokio::pin!(events);

    println!("Listening for AT-SPI events...");

    while let Some(event) = events.next().await {
        let timestamp = Instant::now();

        match event {
            Ok(Event::Object(ObjectEvents::ChildrenChanged(ev))) => {
                let con = atspi.connection().clone();
                // TODO: consider timeout if the application just stops responding (Chromium
                // sometimes)
                let _ = handle_children_changed(ev, timestamp, con).await;
            }
            Ok(Event::Cache(cev)) => {
                println!("{cev:?}");
            }
            Err(e) => {
                println!("{e:?}");
            }
            Ok(_) => {}
        }
    }

    Ok(())
}

async fn handle_children_changed(
    ev: atspi::events::object::ChildrenChangedEvent,
    ts: Instant,
    cn: Connection,
) {
    /*
    We received an event indicating that the child list of some
    accessible object has changed.

    The event provides:
        - the parent (source)
        - the child involved
        - whether it was an add/remove

    We now immediately query the parent's children list.

    If the system were consistent, the event and the query result
    should agree.
    */

    println!("{ev:?}");
    let proxy = &ev.item.as_accessible_proxy(&cn).await;
    let parent = match proxy {
        Ok(p) => p,
        Err(e) => {
            eprintln!("\nFailed to get parent proxy: {:?}", e);
            return;
        }
    };

    let children = match parent.get_children().await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("\nFailed to query children: {:?}", e);
            return;
        }
    };

    // Check whether the event's child is present in the queried snapshot
    let child_present = children.contains(&ev.child);

    match ev.operation {
        Operation::Insert => {
            if !child_present {
                println!("\n=== SYNC VIOLATION (ADD) ===");
                println!("Time: {:?}", ts);
                println!("Event: child added");
                println!("Parent: {:?}", ev.item);
                println!("Children: {:?}", children);
                println!("Child: {:?}", ev.child);
                println!("Observation: child NOT present in parent.get_children()");
                println!();

                /*
                Interpretation:

                We observed an "add" event, but a subsequent query does
                not reflect that addition.

                Possible causes (all allowed by the current model):

                    1. The event was emitted before the state was fully updated.
                    2. The state changed again before our query executed.
                    3. D-Bus delivered the signal before the reply corresponding
                       to a later state.

                Crucially, the API provides NO WAY to distinguish between these.

                From a screen reader perspective, this is problematic:
                    - We are told something exists,
                    - but cannot observe it in the authoritative state.

                This breaks the assumption that events describe real state.
                */
            }
        }
        Operation::Delete => {
            if child_present {
                println!("\n=== SYNC VIOLATION (REMOVE) ===");
                println!("Time: {:?}", ts);
                println!("Event: child removed");
                println!("Parent: {:?}", ev.item);
                println!("Children: {:?}", children);
                println!("Child: {:?}", ev.child);
                println!("Observation: child STILL present in parent.get_children()");
                println!();

                /*
                Interpretation:

                We observed a "remove" event, but the object still appears
                in the parent's children list.

                Again, this is not necessarily an application bug.
                It is allowed because:

                    - There is no atomic "remove + publish state" boundary.
                    - Queries are not tied to a specific version.
                    - Events are not guaranteed to reflect the state
                      observed by subsequent queries.
                    - Events may arrive out of order.

                From a systems perspective, this called a "non-monotonic read":

                    We observe a removal,
                    but a later read returns an earlier state.

                This makes it impossible to build a deterministic state machine that handles all cases.
                */
            }
        }
    }
}
