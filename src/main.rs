async fn fetch_user() -> &'static str {
    // create future
    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    "user"
}
async fn log() {
    // crete future
    println!("log")
}

async fn fetch_user_4() -> &'static str {
    // Assume fetching the user requires a synchronous, blocking library call.
    // Running it directly here would block the async worker and delay log() in join!.
    tokio::task::spawn_blocking(|| {
        // Simulate that blocking call. For a real async delay, use tokio::time::sleep.
        std::thread::sleep(std::time::Duration::from_secs(5));
        "user"
    })
    .await // Yield while the blocking operation runs on a separate pool thread.
    .expect("blocking user fetch panicked")
}

#[tokio::main] // Add runtime
async fn main() {
    // 1 - Fire and forget. Create a separate task, add it to a tasks queue. The root task can exit before this task finishes.
    tokio::spawn(log());

    // 2 - Wait till future complete before proceeding. Executes on the root task.
    let user = fetch_user().await;
    println!("user: {:?}", user);

    // 3 - Race multiple futures on the root task; the unfinished future dropped.
    tokio::select! {
        user = fetch_user() => {
            println!("user: {:?}", user)
        },
        _ = log() => {
            println!("log() finished first")
            // select! drops the unfinished fetch_user() future, cancelling its sleep.
            // Cancellation safety means dropping and restarting an operation loses no progress
            // that matters to correctness. This sleep-only function is safe to cancel.
            // Dropping a future does not automatically stop tasks or subprocesses it started.
        },
    }

    // 4 - Execute multiple futures at once and wait till all finished. Executes on the root task.
    let (user, _) = tokio::join!(fetch_user_4(), log());
    println!("user: {:?}", user);
}
