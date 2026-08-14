use orbit_api::{AnyMsg, BoxStreamFactory, MsgFactory, Subscription, Task};

pub enum Action {
    ExitOrbit,
    ExitModule,
    RedrawModule,
    None,
}

#[derive(Default)]
pub struct UnraveledTask {
    exit_orbit: bool,
    exit_module: bool,
    redraw_module: bool,
}
impl UnraveledTask {
    pub fn merge(&mut self, other: Self) {
        self.exit_orbit |= other.exit_orbit;
        self.exit_module |= other.exit_module;
        self.redraw_module |= other.redraw_module;
    }

    pub fn action(&mut self) -> Action {
        if self.exit_orbit {
            Action::ExitOrbit
        } else if self.exit_module {
            Action::ExitModule
        } else if self.redraw_module {
            Action::RedrawModule
        } else {
            Action::None
        }
    }
}

pub fn unravel_task(shown: bool, t: Task<AnyMsg>) -> (UnraveledTask, ui::task::Task<AnyMsg>) {
    fn go(
        shown: bool,
        t: Task<AnyMsg>,
        ut: &mut UnraveledTask,
        out: &mut Vec<ui::task::Task<AnyMsg>>,
    ) {
        match t {
            Task::None => (),
            Task::Batch(tasks) => {
                for task in tasks {
                    go(shown, task, ut, out);
                }
            }
            Task::RedrawTarget => {
                if shown {
                    out.push(ui::task::Task::redraw())
                }
            }
            Task::RedrawModule => {
                if shown {
                    ut.redraw_module = true
                }
            }
            Task::ExitModule => ut.exit_module = true,
            Task::ExitOrbit => ut.exit_orbit = true,
            Task::Ui(t) => out.push(t),
        }
    }

    let mut ut = UnraveledTask::default();
    let mut out = Vec::new();
    go(shown, t, &mut ut, &mut out);

    if ut.exit_orbit || ut.exit_module {
        out.clear();
    }

    (ut, ui::task::Task::batch(out))
}

#[derive(Default)]
pub struct UnraveledSub {
    pub subs: Vec<Subscription<MsgFactory>>,
    pub streams: Vec<BoxStreamFactory<MsgFactory>>,
}

pub fn unravel_sub(s: orbit_api::Subscription<MsgFactory>) -> UnraveledSub {
    fn unravel_sub_internal(s: orbit_api::Subscription<MsgFactory>, us: &mut UnraveledSub) {
        use orbit_api::Subscription::*;
        match s {
            None => (),
            Stream(factory) => {
                us.streams.push(factory);
            }
            Batch(v) => {
                for child in v {
                    unravel_sub_internal(child, us);
                }
            }
            other => us.subs.push(other),
        }
    }

    let mut usub = UnraveledSub::default();
    unravel_sub_internal(s, &mut usub);
    usub
}
