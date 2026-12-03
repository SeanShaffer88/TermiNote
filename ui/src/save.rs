use std::future::Future;

pub async fn persist_all<T, E, F, Fut>(items: Vec<T>, mut persist: F) -> Result<(), E>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = Result<(), E>>,
{
    for item in items {
        persist(item).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::persist_all;
    use std::{
        cell::RefCell,
        future::Future,
        pin::Pin,
        rc::Rc,
        sync::Arc,
        task::{Context, Poll, Wake, Waker},
    };

    struct ThreadWaker(std::thread::Thread);

    impl Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }

        fn wake_by_ref(self: &Arc<Self>) {
            self.0.unpark();
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let waker = Waker::from(Arc::new(ThreadWaker(std::thread::current())));
        let mut context = Context::from_waker(&waker);
        let mut future = Box::pin(future);
        loop {
            match Pin::as_mut(&mut future).poll(&mut context) {
                Poll::Ready(output) => return output,
                Poll::Pending => std::thread::park(),
            }
        }
    }

    #[test]
    fn persists_each_pending_draft() {
        let persisted = Rc::new(RefCell::new(Vec::new()));
        let observed = persisted.clone();

        let result = block_on(persist_all(vec![1, 2, 3], move |item| {
            observed.borrow_mut().push(item);
            async { Ok::<(), &'static str>(()) }
        }));

        assert_eq!(result, Ok(()));
        assert_eq!(*persisted.borrow(), [1, 2, 3]);
    }

    #[test]
    fn stops_and_returns_error_when_a_draft_cannot_be_saved() {
        let attempted = Rc::new(RefCell::new(Vec::new()));
        let observed = attempted.clone();

        let result = block_on(persist_all(vec![1, 2, 3], move |item| {
            observed.borrow_mut().push(item);
            async move { if item == 2 { Err("disk full") } else { Ok(()) } }
        }));

        assert_eq!(result, Err("disk full"));
        assert_eq!(*attempted.borrow(), [1, 2]);
    }
}
