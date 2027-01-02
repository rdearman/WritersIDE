use super::{ReportFilterChoice, ReportScopeChoice};

#[derive(Clone, Debug, Default)]
pub(super) struct AnalyticsDialogState {
    export_picker: Option<AnalyticsExportPicker>,
    report_dialog: Option<AnalyticsReportDialog>,
}

impl AnalyticsDialogState {
    pub(super) fn export_picker(&self) -> Option<&AnalyticsExportPicker> {
        self.export_picker.as_ref()
    }

    pub(super) fn export_picker_mut(&mut self) -> Option<&mut AnalyticsExportPicker> {
        self.export_picker.as_mut()
    }

    pub(super) fn open_export_picker(&mut self) {
        self.export_picker = Some(AnalyticsExportPicker::default());
    }

    pub(super) fn close_export_picker(&mut self) {
        self.export_picker = None;
    }

    pub(super) fn take_export_picker(&mut self) -> Option<AnalyticsExportPicker> {
        self.export_picker.take()
    }

    pub(super) fn report_dialog(&self) -> Option<&AnalyticsReportDialog> {
        self.report_dialog.as_ref()
    }

    pub(super) fn report_dialog_mut(&mut self) -> Option<&mut AnalyticsReportDialog> {
        self.report_dialog.as_mut()
    }

    pub(super) fn set_report_dialog(&mut self, dialog: AnalyticsReportDialog) {
        self.report_dialog = Some(dialog);
    }

    pub(super) fn clear_report_dialog(&mut self) {
        self.report_dialog = None;
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct AnalyticsExportPicker {
    pub(super) selected: usize,
}

#[derive(Clone, Debug)]
pub(super) enum AnalyticsReportDialog {
    Builder {
        name: String,
        previous_name: Option<String>,
        dimension: story_analysis::report_builder::ReportDimension,
        cross_tab_by: Option<story_analysis::report_builder::ReportDimension>,
        measure: story_analysis::report_builder::ReportMeasure,
        scope_choices: Vec<ReportScopeChoice>,
        scope_node_id: Option<String>,
        publication_profile_name: Option<String>,
        scope_index: usize,
        filters: Vec<ReportFilterChoice>,
        selected_filters: Vec<story_analysis::report_builder::ReportFilter>,
        filter_index: usize,
        focus: usize,
    },
    Saved {
        reports: Vec<story_analysis::report_builder::ReportDefinition>,
        scope_labels: Vec<String>,
        selected: usize,
        confirm_delete: bool,
    },
}
