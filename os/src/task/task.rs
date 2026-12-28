use super::{pid::KernelStack, TaskContext};
use crate::{
    config::TRAP_CONTEXT,
    mm::{MemorySet, VirtAddr, KERNEL_SPACE},
    sync::UPSafeCell,
    trap::{trap_handler, TrapContext},
};
use alloc::{
    sync::{Arc, Weak},
    vec::Vec,
};
#[derive(PartialEq, Debug)]
pub enum State {
    Ready,
    Running,
    Zombie,
}
pub struct Task {
    pub stack: KernelStack,
    pub inner: UPSafeCell<Inner>,
}
pub struct Inner {
    pub cx: TaskContext,
    pub state: State,
    pub space: Option<MemorySet>,
    pub parent: Weak<Task>,
    pub children: Vec<Arc<Task>>,
    pub exit_code: i32,
}
impl Inner {
    pub fn memory(&self) -> &MemorySet {
        self.space.as_ref().unwrap()
    }
    pub fn trap(&mut self) -> &mut TrapContext {
        let ppn = self
            .memory()
            .translate(VirtAddr(TRAP_CONTEXT).floor())
            .unwrap()
            .ppn();
        unsafe { ppn.get_mut() }
    }
    fn reset(&mut self, top: usize, sp: usize, entry: usize) {
        *self.trap() = TrapContext::app_init_context(
            entry,
            sp,
            KERNEL_SPACE.exclusive_access().token(),
            top,
            trap_handler as *const () as usize,
        );
    }
}
impl Task {
    fn create(space: MemorySet, parent: Weak<Task>) -> Arc<Self> {
        let stack = KernelStack::new();
        let inner = Inner {
            cx: TaskContext::goto_trap_return(stack.top),
            state: State::Ready,
            space: Some(space),
            parent,
            children: Vec::new(),
            exit_code: 0,
        };
        Arc::new(Self {
            stack,
            inner: unsafe { UPSafeCell::new(inner) },
        })
    }
    pub fn new(elf: &[u8]) -> Arc<Self> {
        let (space, sp, entry) = MemorySet::from_elf(elf);
        let task = Self::create(space, Weak::new());
        task.inner
            .exclusive_access()
            .reset(task.stack.top, sp, entry);
        task
    }
    pub fn fork(self: &Arc<Self>) -> Arc<Self> {
        let mut inner = self.inner.exclusive_access();
        let child = Self::create(inner.memory().copy_user(), Arc::downgrade(self));
        {
            let mut child_inner = child.inner.exclusive_access();
            let trap = child_inner.trap();
            trap.kernel_sp = child.stack.top;
            trap.x[10] = 0;
        }
        inner.children.push(child.clone());
        child
    }
    pub fn exec(&self, elf: &[u8]) {
        let (space, sp, entry) = MemorySet::from_elf(elf);
        let mut inner = self.inner.exclusive_access();
        inner.space = Some(space);
        inner.reset(self.stack.top, sp, entry);
    }
}
