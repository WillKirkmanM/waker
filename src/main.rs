use std::sync::Arc;
use std::task::{Wake, Waker};
use std::thread::{self, Thread};

struct ThreadWaker {
    thread: Thread,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        println!("Task is ready! Unparking thread...");
        self.thread.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        println!("Task is ready! Unparking thread (by ref)...");
        self.thread.unpark();
    }
}

fn main() {
    let my_waker = Arc::new(ThreadWaker {
        thread: thread::current(),
    });

    let waker: Waker = Waker::from(my_waker);

    waker.wake();
}