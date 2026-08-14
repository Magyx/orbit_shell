use ui::{
    graphics::{Engine, TargetId},
    render::pipeline::PipelineRegistration,
    theme::Theme,
    widget::Element,
};

use crate::{AnyMsg, Event, MsgFactory, OrbitCtl, SendMsg, Subscription, Task};

pub const ORBIT_ABI_VERSION: u32 = 1;

pub const ORBIT_INIT_OK: i32 = 0;
pub const ORBIT_INIT_NULL: i32 = -1;
pub const ORBIT_INIT_TOO_SHORT: i32 = -2;
pub const ORBIT_INIT_TOO_LATE: i32 = -3;

#[repr(C)]
pub struct HostAbi {
    pub size: usize,
    pub abi_version: u32,
    pub pipeline_slot_alloc: ui::render::pipeline::SlotAlloc,
}

impl HostAbi {
    pub fn current() -> Self {
        Self {
            size: core::mem::size_of::<Self>(),
            abi_version: ORBIT_ABI_VERSION,
            pipeline_slot_alloc: ui::render::pipeline::slot_alloc(),
        }
    }
}

pub fn init_error(code: i32) -> &'static str {
    match code {
        ORBIT_INIT_NULL => "host passed a null HostAbi",
        ORBIT_INIT_TOO_SHORT => "host HostAbi is older/shorter than the module expects",
        ORBIT_INIT_TOO_LATE => "module assigned pipeline slots before init ran",
        _ => "unknown init failure",
    }
}

#[derive(Clone)]
pub struct Manifest {
    pub name: &'static str,
    pub commands: &'static [&'static str],
    pub options: ui::sctk::Options,
    pub show_on_startup: bool,
    pub persistent_state: bool,
}

pub trait OrbitModuleDyn: 'static {
    fn manifest(&self) -> &Manifest;
    fn cleanup<'a>(&mut self, engine: &mut Engine<'a>);

    fn validate_config_raw(&self, cfg: &yaml_serde::Value) -> Result<(), String>;
    fn validate_config(&self, cfg: &yaml_serde::Value) -> Result<(), String>;
    fn apply_config<'a>(
        &mut self,
        engine: &mut Engine<'a>,
        config: &yaml_serde::Value,
        options: &mut ui::sctk::Options,
    ) -> bool;
    fn pipelines(&self) -> &[PipelineRegistration];
    fn update<'a>(
        &mut self,
        ctl: &mut OrbitCtl<'_>,
        tid: Option<TargetId>,
        engine: &mut Engine<'a>,
        event: &Event<AnyMsg>,
    ) -> Task<AnyMsg>;
    fn on_broadcast(
        &mut self,
        ctl: &mut OrbitCtl<'_>,
        tid: Option<TargetId>,
        key: &'static str,
    ) -> Task<AnyMsg>;
    fn view(&self, tid: &TargetId, theme: &Theme) -> Element;
    fn command_message(&self, command: &str) -> Option<SendMsg>;

    fn subscriptions(&self) -> Subscription<MsgFactory>;
}
