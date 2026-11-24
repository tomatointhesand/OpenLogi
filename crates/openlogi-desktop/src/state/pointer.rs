use std::collections::{HashMap, HashSet};

use openlogi_core::hid::Dpi;
use swr_core::{Runtime, SwrClient};

use crate::services::device_reads::DeviceReads;

use super::{AppState, DEFAULT_DPI};
use openlogi_core::config::ConfigKey;

pub(super) struct PointerState {
    pub(super) dpi: Dpi,
    pub(super) reads: DeviceReads,
    /// Also holds a mouse whose write the agent could not deliver.
    pub(super) refused_pointer_speeds: HashSet<ConfigKey>,
    /// Also holds a device whose write the agent could not deliver.
    pub(super) refused_force_sensing: HashSet<ConfigKey>,
    /// Each mouse's stored-profile DPI stages: what it holds and the draft.
    pub(super) profile_panels: HashMap<ConfigKey, super::profile_dpi::ProfilePanel>,
    /// Each mouse's stored LED setting, once asked for.
    pub(super) led_panels: HashMap<ConfigKey, super::profile_led::LedPanel>,
    /// Each mouse's draft pick and save state for keeping a report rate in
    /// its stored profile.
    pub(super) report_rate_profile_panels:
        HashMap<ConfigKey, super::profile_report_rate::ReportRateProfilePanel>,
}

impl Default for PointerState {
    fn default() -> Self {
        Self {
            dpi: DEFAULT_DPI,
            reads: DeviceReads::default(),
            refused_pointer_speeds: HashSet::new(),
            refused_force_sensing: HashSet::new(),
            profile_panels: HashMap::new(),
            led_panels: HashMap::new(),
            report_rate_profile_panels: HashMap::new(),
        }
    }
}

impl AppState {
    pub(crate) fn connect_device_reads(
        &mut self,
        client: SwrClient,
        runtime: std::sync::Arc<dyn Runtime>,
    ) {
        self.pointer.reads.connect(client.clone(), runtime.clone());
        self.disable_keys_reads.connect(client, runtime);
    }
}
