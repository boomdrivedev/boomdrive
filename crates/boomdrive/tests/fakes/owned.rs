//! The runner's children as a test gives them to the runner's tools:
//! owned on a scratch state folder, on an edge of the test's own with
//! the IO driver that tokio's child processes need, as `boomdrive run`'s
//! edge is built, each that is left ended when they drop
//! (the-runners-processes-go-through-weir-residents-child-call).

#![allow(dead_code)]

use boomdrive::children::{self, OnEdge, CHILDREN};
use std::path::Path;
use std::sync::Arc;
use tokio::runtime::Runtime;
use weir_resident::children::{Children, Run};
use weir_resident::tasks::Tasks;

/// The runner's children on a scratch state folder, under a runtime of
/// their own.
pub struct Owned {
    runtime: Option<Runtime>,
    tasks: Tasks,
    children: Children,
}

impl Owned {
    /// The runner's children on the state folder `state`, made where it
    /// is not, their records in its `children/`.
    pub fn new(state: &Path) -> Owned {
        std::fs::create_dir_all(state).expect("the state folder");
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("the edge's runtime");
        let tasks = Tasks::new();
        let children = runtime
            .block_on(children::own(state, &tasks, CHILDREN))
            .expect("the runner's children");
        Owned {
            runtime: Some(runtime),
            tasks,
            children,
        }
    }

    /// The plain child call over the children.
    pub fn run(&self) -> Arc<dyn Run> {
        Arc::new(self.children.clone())
    }

    /// The children on their edge, for a relay and a preview.
    pub fn on_edge(&self) -> OnEdge {
        OnEdge::new(
            self.children.clone(),
            self.runtime
                .as_ref()
                .expect("the edge's runtime")
                .handle()
                .clone(),
        )
    }

    /// The folder of the children's records.
    pub fn folder(&self) -> &Path {
        self.children.folder()
    }
}

impl Drop for Owned {
    /// Each child that is left ends with its grace, and the runtime goes.
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.block_on(self.tasks.stop());
        }
    }
}
