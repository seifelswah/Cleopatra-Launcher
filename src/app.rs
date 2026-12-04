use crate::accounts::microsoft::DeviceCode;
use crate::accounts::{Account, AccountKind, AccountStore};
use crate::instances::{Instance, InstanceSettings, LoaderKind};
use crate::mods::content::{InstallPlan, InstalledItem, UpdateInfo};
use crate::mods::modrinth::{
    Project, SearchHit, SearchIndex, SearchRequest, SearchResults, Version,
};
use crate::mods::ContentType;
use crate::storage::Settings;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::PathBuf,
    sync::mpsc::Receiver,
};
use tokio::sync::mpsc::UnboundedSender;

#[derive(Clone, Debug)]
pub enum ImageSource {
    Path(std::path::PathBuf),
    Url(String),
}

#[derive(Debug)]
pub enum Command {
    SaveSettings(Settings),
    LoadInstances,
    SaveInstances(Vec<Instance>),
    CreateInstance {
        name: String,
        version: crate::minecraft::VersionEntry,
        loader: crate::instances::Loader,
        category: String,
        settings: InstanceSettings,
        base_dir: Option<String>,
    },
    DuplicateInstance {
        instance: Instance,
        name: String,
        existing_folders: Vec<String>,
        base_dir: Option<String>,
    },
    ImportInstance {
        name: String,
        path: std::path::PathBuf,
        category: String,
        settings: InstanceSettings,
        versions: Vec<crate::minecraft::VersionEntry>,
    },
    DeleteInstance {
        instance: Instance,
        remove_files: bool,
        base_dir: Option<String>,
    },
    OpenInstanceFolder(std::path::PathBuf),
    OpenLogs,
    PickGameDirectory,
    PickImportFolder,
    PickInstanceDirectory,
    PickInstanceIcon,
    LoadVersions,
    LoadLoaderVersions {
        kind: LoaderKind,
        game_version: String,
    },
    LoadJavaRuntimes,
    LoadSystemMemory,
    InstallInstance {
        instance: Instance,
        concurrency: usize,
    },
    LaunchGame {
        report: Box<crate::minecraft::installer::InstallReport>,
        instance: Instance,
        account: Account,
    },
    LoadAccounts,
    SaveAccounts(AccountStore),
    MicrosoftSignIn {
        client_id: String,
    },
    CancelMicrosoftSignIn,
    RemoveAccount {
        store: AccountStore,
        id: String,
        kind: AccountKind,
    },
    ModrinthSearch {
        request_id: u64,
        request: SearchRequest,
    },
    ModrinthProject {
        key: String,
        id: String,
    },
    ModrinthVersions {
        key: String,
        instance: Instance,
        kind: ContentType,
        project_id: String,
    },
    PlanContent {
        request_id: u64,
        instance: Instance,
        kind: ContentType,
        project_id: String,
        version_id: Option<String>,
    },
    InstallContent {
        instance: Instance,
        plan: Box<InstallPlan>,
        concurrency: usize,
    },
    LoadInstalled {
        request_id: u64,
        instance: Instance,
        kind: ContentType,
    },
    SetContentEnabled {
        instance: Instance,
        kind: ContentType,
        filename: String,
        enabled: bool,
    },
    RemoveContent {
        instance: Instance,
        kind: ContentType,
        filename: String,
    },
    CheckUpdates {
        instance: Instance,
        kind: ContentType,
    },
    LoadImage {
        key: String,
        source: ImageSource,
    },
    OpenUrl(String),
}
#[derive(Debug)]
pub enum Event {
    SettingsLoaded(Result<Settings, String>),
    SettingsSaved(Result<(), String>),
    InstancesLoaded(Result<Vec<Instance>, String>),
    InstancesSaved(Result<(), String>),
    InstanceCreated(Result<Instance, String>),
    InstanceAdded(Result<Instance, String>),
    InstanceRemoved(Result<String, String>),
    InstanceFolderOpened(Result<(), String>),
    GameDirectoryPicked(Option<String>),
    ImportFolderPicked(Option<std::path::PathBuf>),
    InstanceDirectoryPicked(Option<String>),
    InstanceIconPicked(Option<std::path::PathBuf>),
    VersionsLoaded(Result<Vec<crate::minecraft::VersionEntry>, String>),
    LoaderVersionsLoaded {
        kind: LoaderKind,
        game_version: String,
        result: Result<Vec<String>, String>,
    },
    JavaRuntimesLoaded(Result<Vec<crate::minecraft::java::JavaRuntime>, String>),
    SystemMemoryLoaded(Option<u64>),
    InstallProgress(usize, usize, String),
    InstallationFinished(Result<(String, crate::minecraft::installer::InstallReport), String>),
    AccountsLoaded(Result<AccountStore, String>),
    AccountsSaved(Result<(), String>),
    MicrosoftDeviceCode(DeviceCode),
    MicrosoftSignedIn(Result<Account, String>),
    AccountRemoved(Result<String, String>),
    SearchLoaded {
        request_id: u64,
        result: Result<SearchResults, String>,
    },
    ProjectLoaded {
        key: String,
        result: Result<Project, String>,
    },
    ProjectVersionsLoaded {
        key: String,
        result: Result<Vec<Version>, String>,
    },
    ContentPlanReady {
        request_id: u64,
        result: Result<InstallPlan, String>,
    },
    ContentProgress {
        folder: String,
        done: usize,
        total: usize,
        path: String,
    },
    ContentInstalled {
        folder: String,
        kind: ContentType,
        result: Result<String, String>,
    },
    ContentListLoaded {
        request_id: u64,
        folder: String,
        kind: ContentType,
        result: Result<Vec<InstalledItem>, String>,
    },
    ContentToggled(Result<String, String>),
    UpdatesLoaded {
        folder: String,
        kind: ContentType,
        result: Result<Vec<UpdateInfo>, String>,
    },
    ImageLoaded {
        key: String,
        result: Result<(u32, u32, Vec<u8>), String>,
    },
    UrlOpened(Result<(), String>),
    GameState(GameState),
    GameLog(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Idle,
    Starting,
    Running,
    Exited,
    Crashed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Instances,
    Modrinth,
    Accounts,
    Downloads,
    Settings,
}
impl Page {
    pub const ALL: [(Self, &'static str, &'static str); 6] = [
        (Self::Home, "Home", "Home"),
        (Self::Instances, "Instances", "Instances"),
        (Self::Modrinth, "Modrinth", "Mods"),
        (Self::Accounts, "Accounts", "Accounts"),
        (Self::Downloads, "Downloads", "Downloads"),
        (Self::Settings, "Settings", "Settings"),
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InstanceTab {
    Overview,
    Mods,
    ResourcePacks,
    Shaders,
    Settings,
    Files,
}

impl InstanceTab {
    pub(crate) fn content_kind(self) -> Option<ContentType> {
        match self {
            Self::Mods => Some(ContentType::Mod),
            Self::ResourcePacks => Some(ContentType::ResourcePack),
            Self::Shaders => Some(ContentType::Shader),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PendingPlan {
    pub folder: String,
    pub kind: ContentType,
    pub plan: InstallPlan,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ProjectView {
    pub id: String,
    pub project: Option<Project>,
    pub versions: Option<Vec<Version>>,
    pub error: Option<String>,
    pub versions_error: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) enum SignInState {
    Idle,
    Starting,
    Waiting(DeviceCode),
}

pub struct App {
    pub page: Page,
    pub(crate) settings: Settings,
    pub(crate) accent_edit: String,
    pub(crate) client_id_edit: String,
    pub(crate) error: Option<String>,
    pub(crate) notice: Option<String>,
    pub(crate) commands: UnboundedSender<Command>,
    events: Receiver<Event>,
    logo: Option<egui::TextureHandle>,
    pub(crate) loaded: bool,
    pub(crate) last_translucent: bool,
    pub(crate) instance_sort: usize,
    pub(crate) account_sort: usize,
    pub(crate) content_sort: usize,
    pub(crate) versions: Vec<crate::minecraft::VersionEntry>,
    pub(crate) versions_requested: bool,
    pub(crate) versions_load_failed: bool,
    pub(crate) java_runtimes: Vec<crate::minecraft::java::JavaRuntime>,
    pub(crate) java_runtimes_loaded: bool,
    pub(crate) java_runtimes_error: Option<String>,
    pub(crate) java_requested: bool,
    pub(crate) total_memory_mb: Option<u64>,
    pub(crate) instances: Vec<Instance>,
    pub(crate) instances_loaded: bool,
    pub(crate) selected_instance: Option<String>,
    pub(crate) new_instance_name: String,
    pub(crate) new_instance_version: String,
    pub(crate) new_loader_kind: LoaderKind,
    pub(crate) new_loader_version: String,
    pub(crate) new_category: String,
    pub(crate) loader_versions: Vec<String>,
    pub(crate) loader_versions_key: Option<(LoaderKind, String)>,
    pub(crate) loader_versions_loading: bool,
    pub(crate) loader_versions_error: Option<String>,
    pub(crate) rename_target: Option<String>,
    pub(crate) rename_name: String,
    pub(crate) category_edit_for: Option<String>,
    pub(crate) category_edit: String,
    pub(crate) duplicate_target: Option<String>,
    pub(crate) duplicate_name: String,
    pub(crate) pending_delete: Option<String>,
    pub(crate) delete_files: bool,
    pub(crate) import_path: Option<PathBuf>,
    pub(crate) import_name: String,
    pub(crate) import_category: String,
    pub(crate) directory_target: Option<String>,
    pub(crate) instance_tab: InstanceTab,
    pub(crate) instance_settings_draft: Option<(String, InstanceSettings)>,
    pub(crate) install_progress: Option<(usize, usize, String)>,
    pub(crate) installing: Option<String>,
    pub(crate) game_state: GameState,
    pub(crate) game_logs: VecDeque<String>,
    pub(crate) accounts: AccountStore,
    pub(crate) accounts_loaded: bool,
    pub(crate) sign_in_state: SignInState,
    pub(crate) new_offline_name: String,
    pub(crate) pending_account_delete: Option<String>,
    pub(crate) content_tab: ContentType,
    pub(crate) search_query: String,
    pub(crate) search_category: String,
    pub(crate) search_index: SearchIndex,
    pub(crate) search_offset: usize,
    pub(crate) search_request_id: u64,
    pub(crate) search_loading: bool,
    pub(crate) search_results: Vec<SearchHit>,
    pub(crate) search_total: u64,
    pub(crate) search_error: Option<String>,
    pub(crate) search_ran_for: Option<String>,
    pub(crate) project_view: Option<ProjectView>,
    pub(crate) plan_request_id: u64,
    pub(crate) plan_loading: bool,
    pub(crate) pending_plan: Option<PendingPlan>,
    pub(crate) content_progress: Option<(String, usize, usize, String)>,
    pub(crate) installed: HashMap<(String, ContentType), Vec<InstalledItem>>,
    pub(crate) installed_loading: HashSet<(String, ContentType)>,
    pub(crate) installed_requests: HashMap<(String, ContentType), u64>,
    pub(crate) updates: HashMap<(String, ContentType), Vec<UpdateInfo>>,
    pub(crate) updates_loading: HashSet<(String, ContentType)>,
    pub(crate) pending_content_delete: Option<(String, ContentType, String)>,
    pub(crate) textures: HashMap<String, egui::TextureHandle>,
    pub(crate) image_requests: HashSet<String>,
    pub(crate) request_counter: u64,
}

impl App {
    pub fn new(
        commands: UnboundedSender<Command>,
        events: Receiver<Event>,
        logo: Option<egui::TextureHandle>,
    ) -> Self {
        let default = Settings::default();
        let mut app = Self {
            page: Page::Home,
            accent_edit: default.accent_hex.clone(),
            client_id_edit: default.microsoft_client_id.clone(),
            settings: default,
            error: None,
            notice: None,
            commands,
            events,
            logo,
            loaded: false,
            last_translucent: false,
            instance_sort: 0,
            account_sort: 0,
            content_sort: 0,
            versions: Vec::new(),
            versions_requested: false,
            versions_load_failed: false,
            java_runtimes: Vec::new(),
            java_runtimes_loaded: false,
            java_runtimes_error: None,
            java_requested: false,
            total_memory_mb: None,
            instances: Vec::new(),
            instances_loaded: false,
            selected_instance: None,
            new_instance_name: String::new(),
            new_instance_version: String::new(),
            new_loader_kind: LoaderKind::Vanilla,
            new_loader_version: String::new(),
            new_category: String::new(),
            loader_versions: Vec::new(),
            loader_versions_key: None,
            loader_versions_loading: false,
            loader_versions_error: None,
            rename_target: None,
            rename_name: String::new(),
            category_edit_for: None,
            category_edit: String::new(),
            duplicate_target: None,
            duplicate_name: String::new(),
            pending_delete: None,
            delete_files: false,
            import_path: None,
            import_name: String::new(),
            import_category: String::new(),
            directory_target: None,
            instance_tab: InstanceTab::Overview,
            instance_settings_draft: None,
            install_progress: None,
            installing: None,
            game_state: GameState::Idle,
            game_logs: VecDeque::new(),
            accounts: AccountStore::default(),
            accounts_loaded: false,
            sign_in_state: SignInState::Idle,
            new_offline_name: String::new(),
            pending_account_delete: None,
            content_tab: ContentType::Mod,
            search_query: String::new(),
            search_category: String::new(),
            search_index: SearchIndex::Relevance,
            search_offset: 0,
            search_request_id: 0,
            search_loading: false,
            search_results: Vec::new(),
            search_total: 0,
            search_error: None,
            search_ran_for: None,
            project_view: None,
            plan_request_id: 0,
            plan_loading: false,
            pending_plan: None,
            content_progress: None,
            installed: HashMap::new(),
            installed_loading: HashSet::new(),
            installed_requests: HashMap::new(),
            updates: HashMap::new(),
            updates_loading: HashSet::new(),
            pending_content_delete: None,
            textures: HashMap::new(),
            image_requests: HashSet::new(),
            request_counter: 0,
        };
        for command in [
            Command::LoadInstances,
            Command::LoadVersions,
            Command::LoadAccounts,
            Command::LoadSystemMemory,
        ] {
            if app.commands.send(command).is_err() {
                app.error = Some("Could not reach the launcher worker.".into());
                break;
            }
        }
        app.versions_requested = true;
        app
    }

    pub(crate) fn selected(&self) -> Option<&Instance> {
        let folder = self.selected_instance.as_ref()?;
        self.instances.iter().find(|item| &item.folder == folder)
    }

    pub(crate) fn selected_account(&self) -> Option<Account> {
        self.accounts.selected_account().cloned()
    }

    pub(crate) fn persist(&mut self) {
        if self
            .commands
            .send(Command::SaveSettings(self.settings.clone()))
            .is_err()
        {
            self.error = Some("Settings could not be queued for saving.".into());
        }
    }

    pub(crate) fn persist_instances(&mut self) {
        if self
            .commands
            .send(Command::SaveInstances(self.instances.clone()))
            .is_err()
        {
            self.error = Some("Instances could not be queued for saving.".into());
        }
    }

    pub(crate) fn persist_selection(&mut self) {
        self.settings.selected_instance = self.selected_instance.clone();
        self.persist();
    }

    pub(crate) fn save_accounts(&mut self) {
        if self
            .commands
            .send(Command::SaveAccounts(self.accounts.clone()))
            .is_err()
        {
            self.error = Some("Accounts could not be queued for saving.".into());
        }
    }

    pub(crate) fn select(&mut self, folder: String) {
        if self.selected_instance.as_deref() != Some(folder.as_str()) {
            self.selected_instance = Some(folder);
            self.pending_delete = None;
            self.rename_target = None;
            self.duplicate_target = None;
            self.instance_settings_draft = None;
            self.persist_selection();
        }
    }

    pub(crate) fn request_image(&mut self, key: String, source: ImageSource) {
        if self.textures.contains_key(&key) || !self.image_requests.insert(key.clone()) {
            return;
        }
        if self
            .commands
            .send(Command::LoadImage { key, source })
            .is_err()
        {
            self.error = Some("Could not queue an image download.".into());
        }
    }

    pub(crate) fn request_skin(&mut self, account: &Account) {
        if let Some(url) = &account.skin_url {
            self.request_image(
                format!("skin:{}:{url}", account.id),
                ImageSource::Url(url.clone()),
            );
        }
    }

    pub(crate) fn request_instance_icon(&mut self, instance: &Instance) {
        if let Some(icon) = &instance.icon {
            self.request_image(
                format!("icon:{}:{}", instance.folder, icon.display()),
                ImageSource::Path(icon.clone()),
            );
        }
    }

    pub(crate) fn texture_id(&self, key: &str) -> Option<egui::TextureId> {
        self.textures.get(key).map(egui::TextureHandle::id)
    }

    pub(crate) fn auto_requests(&mut self) {
        if self.page == Page::Modrinth && self.project_view.is_none() {
            let instance_key = self
                .selected()
                .map(|instance| {
                    format!(
                        "{}|{}|{}",
                        instance.folder,
                        instance.version,
                        instance.loader.kind.label()
                    )
                })
                .unwrap_or_else(|| "none".into());
            let key = format!("{:?}|{instance_key}", self.content_tab);
            if self.search_ran_for.as_deref() != Some(&key) && !self.search_loading {
                self.search_ran_for = Some(key);
                self.search_offset = 0;
                self.run_search();
            }
        }
        let kind = match self.page {
            Page::Modrinth => Some(self.content_tab),
            Page::Instances => self.instance_tab.content_kind(),
            _ => None,
        };
        if let (Some(kind), Some(instance)) = (kind, self.selected().cloned()) {
            let key = (instance.folder.clone(), kind);
            if !self.installed.contains_key(&key) && !self.installed_loading.contains(&key) {
                self.request_installed(&instance, kind);
            }
        }
    }

    pub(crate) fn run_search(&mut self) {
        self.request_counter = self.request_counter.wrapping_add(1);
        self.search_request_id = self.request_counter;
        self.search_loading = true;
        self.search_error = None;
        let instance = self.selected().cloned();
        let loader = instance
            .as_ref()
            .and_then(|instance| match self.content_tab {
                ContentType::Mod if instance.loader.kind != LoaderKind::Vanilla => {
                    Some(instance.loader.kind.modrinth_name().to_owned())
                }
                ContentType::Shader => Some("iris,optifine,canvas".into()),
                _ => None,
            });
        let request = SearchRequest {
            query: self.search_query.trim().to_owned(),
            content_type: self.content_tab,
            game_version: instance.map(|instance| instance.version),
            loader,
            category: Some(self.search_category.trim().to_owned())
                .filter(|value| !value.is_empty()),
            index: self.search_index,
            offset: self.search_offset,
        };
        if self
            .commands
            .send(Command::ModrinthSearch {
                request_id: self.search_request_id,
                request,
            })
            .is_err()
        {
            self.search_loading = false;
            self.search_error = Some("Could not queue the Modrinth search.".into());
        }
    }

    pub(crate) fn plan_content(
        &mut self,
        kind: ContentType,
        project_id: String,
        version_id: Option<String>,
    ) {
        let Some(instance) = self.selected().cloned() else {
            self.error = Some("Select an instance before installing content.".into());
            return;
        };
        self.request_counter = self.request_counter.wrapping_add(1);
        self.plan_request_id = self.request_counter;
        self.plan_loading = true;
        self.error = None;
        if self
            .commands
            .send(Command::PlanContent {
                request_id: self.plan_request_id,
                instance,
                kind,
                project_id,
                version_id,
            })
            .is_err()
        {
            self.plan_loading = false;
            self.error = Some("Could not queue the installation plan.".into());
        }
    }

    pub(crate) fn request_installed(&mut self, instance: &Instance, kind: ContentType) {
        self.request_counter = self.request_counter.wrapping_add(1);
        let request_id = self.request_counter;
        let key = (instance.folder.clone(), kind);
        self.installed_loading.insert(key.clone());
        self.installed_requests.insert(key, request_id);
        if self
            .commands
            .send(Command::LoadInstalled {
                request_id,
                instance: instance.clone(),
                kind,
            })
            .is_err()
        {
            self.error = Some("Could not refresh the installed content list.".into());
        }
    }

    pub(crate) fn invalidate_content(&mut self, folder: &str) {
        self.installed.retain(|key, _| key.0 != folder);
        self.updates.retain(|key, _| key.0 != folder);
    }

    pub(crate) fn start_install(&mut self, instance: &Instance) {
        self.error = None;
        if self
            .commands
            .send(Command::InstallInstance {
                instance: instance.clone(),
                concurrency: self.settings.download_concurrency as usize,
            })
            .is_ok()
        {
            self.install_progress = Some((0, 1, "Preparing installation".into()));
            self.installing = Some(instance.folder.clone());
        } else {
            self.error = Some("Could not queue the installation.".into());
        }
    }

    pub(crate) fn maybe_load_loader_versions(&mut self) {
        if self.new_loader_kind == LoaderKind::Vanilla
            || !matches!(self.new_loader_kind, LoaderKind::Fabric | LoaderKind::Quilt)
            || self.new_instance_version.is_empty()
        {
            return;
        }
        let key = (self.new_loader_kind, self.new_instance_version.clone());
        if self.loader_versions_key.as_ref() == Some(&key) {
            return;
        }
        self.loader_versions_key = Some(key.clone());
        self.loader_versions_loading = true;
        self.loader_versions_error = None;
        self.loader_versions.clear();
        self.new_loader_version.clear();
        if self
            .commands
            .send(Command::LoadLoaderVersions {
                kind: key.0,
                game_version: key.1,
            })
            .is_err()
        {
            self.loader_versions_loading = false;
            self.loader_versions_error = Some("Could not queue the loader version request.".into());
        }
    }
}

impl App {
    fn handle_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::SettingsLoaded(Ok(settings)) => {
                    self.accent_edit = settings.accent_hex.clone();
                    self.client_id_edit = settings.microsoft_client_id.clone();
                    self.settings = settings;
                    crate::ui::theme::set_dark(self.settings.dark_mode);
                    self.last_translucent = self.settings.translucent;
                    if let Some(folder) = self.settings.selected_instance.clone() {
                        if self.instances.iter().any(|item| item.folder == folder) {
                            self.selected_instance = Some(folder);
                        }
                    }
                    self.loaded = true;
                }
                Event::SettingsLoaded(Err(error)) | Event::SettingsSaved(Err(error)) => {
                    tracing::error!(%error, "Launcher background operation failed");
                    self.error = Some(error);
                    self.loaded = true;
                }
                Event::SettingsSaved(Ok(())) => {}
                Event::InstancesLoaded(Ok(instances)) => {
                    self.instances = instances;
                    self.instances_loaded = true;
                    let saved = self.settings.selected_instance.clone();
                    self.selected_instance = saved
                        .filter(|folder| self.instances.iter().any(|item| &item.folder == folder))
                        .or_else(|| self.instances.first().map(|item| item.folder.clone()));
                    let all = self.instances.clone();
                    for instance in &all {
                        self.request_instance_icon(instance);
                    }
                }
                Event::InstancesLoaded(Err(error)) => {
                    self.instances_loaded = true;
                    self.error = Some(error);
                }
                Event::InstancesSaved(Ok(())) => {}
                Event::InstancesSaved(Err(error)) => self.error = Some(error),
                Event::InstanceCreated(Ok(instance)) | Event::InstanceAdded(Ok(instance)) => {
                    self.selected_instance = Some(instance.folder.clone());
                    self.instances.retain(|item| item.folder != instance.folder);
                    self.instances.push(instance.clone());
                    self.new_instance_name.clear();
                    self.new_category.clear();
                    self.import_path = None;
                    self.import_name.clear();
                    self.import_category.clear();
                    self.pending_delete = None;
                    self.instance_settings_draft = None;
                    self.request_instance_icon(&instance);
                    self.persist_selection();
                    self.persist_instances();
                    self.notice = Some(format!("Added instance {}.", instance.name));
                }
                Event::InstanceCreated(Err(error)) | Event::InstanceAdded(Err(error)) => {
                    self.error = Some(error)
                }
                Event::InstanceRemoved(Ok(folder)) => {
                    self.instances.retain(|instance| instance.folder != folder);
                    if self.selected_instance.as_deref() == Some(folder.as_str()) {
                        self.selected_instance =
                            self.instances.first().map(|item| item.folder.clone());
                    }
                    self.pending_delete = None;
                    self.persist_selection();
                    self.persist_instances();
                    self.notice = Some("Instance removed.".into());
                }
                Event::InstanceRemoved(Err(error)) => self.error = Some(error),
                Event::InstanceFolderOpened(Err(error)) => self.error = Some(error),
                Event::InstanceFolderOpened(Ok(())) => {}
                Event::GameDirectoryPicked(Some(path)) => {
                    self.settings.game_directory = Some(path);
                    self.persist();
                }
                Event::GameDirectoryPicked(None) => {}
                Event::ImportFolderPicked(Some(path)) => {
                    if self.import_name.trim().is_empty() {
                        self.import_name = path
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or("Imported instance")
                            .to_owned();
                    }
                    self.import_path = Some(path);
                }
                Event::ImportFolderPicked(None) => {}
                Event::InstanceDirectoryPicked(Some(path)) => {
                    if let Some(folder) = self.directory_target.take() {
                        if let Some(instance) =
                            self.instances.iter_mut().find(|item| item.folder == folder)
                        {
                            instance.settings.game_directory = Some(path.clone());
                        }
                        if let Some((draft_folder, draft)) = &mut self.instance_settings_draft {
                            if draft_folder == &folder {
                                draft.game_directory = Some(path.clone());
                            }
                        }
                        self.persist_instances();
                        self.notice = Some("Custom game directory updated.".into());
                    }
                }
                Event::InstanceDirectoryPicked(None) => {
                    self.directory_target = None;
                }
                Event::InstanceIconPicked(Some(path)) => {
                    if let Some(folder) = self.selected_instance.clone() {
                        if let Some(instance) =
                            self.instances.iter_mut().find(|item| item.folder == folder)
                        {
                            instance.icon = Some(path.clone());
                            let icon = instance.clone();
                            self.request_instance_icon(&icon);
                        }
                        self.persist_instances();
                        self.notice = Some("Instance icon updated.".into());
                    }
                }
                Event::InstanceIconPicked(None) => {}
                Event::VersionsLoaded(Ok(versions)) => {
                    self.versions_load_failed = false;
                    if self.new_instance_version.is_empty() {
                        self.new_instance_version = versions
                            .first()
                            .map(|version| version.id.clone())
                            .unwrap_or_default();
                    }
                    self.versions = versions;
                }
                Event::VersionsLoaded(Err(error)) => {
                    self.versions_load_failed = true;
                    self.error = Some(error);
                }
                Event::LoaderVersionsLoaded {
                    kind,
                    game_version,
                    result,
                } => {
                    if self.loader_versions_key.as_ref() == Some(&(kind, game_version.clone())) {
                        self.loader_versions_loading = false;
                        match result {
                            Ok(versions) => {
                                self.loader_versions_error = None;
                                if self.new_loader_version.is_empty() {
                                    self.new_loader_version =
                                        versions.first().cloned().unwrap_or_default();
                                }
                                self.loader_versions = versions;
                            }
                            Err(error) => {
                                self.loader_versions_error = Some(error);
                                self.loader_versions.clear();
                            }
                        }
                    }
                }
                Event::JavaRuntimesLoaded(result) => {
                    self.java_runtimes_loaded = true;
                    match result {
                        Ok(runtimes) => {
                            self.java_runtimes = runtimes;
                            self.java_runtimes_error = None;
                        }
                        Err(error) => self.java_runtimes_error = Some(error),
                    }
                }
                Event::SystemMemoryLoaded(memory) => self.total_memory_mb = memory,
                Event::InstallProgress(done, total, path) => {
                    self.install_progress = Some((done, total, path));
                }
                Event::InstallationFinished(Ok((folder, report))) => {
                    if let Some(instance) =
                        self.instances.iter_mut().find(|item| item.folder == folder)
                    {
                        instance.installed = Some(report);
                    }
                    self.install_progress = None;
                    self.installing = None;
                    self.persist_instances();
                    self.notice = Some("Installation finished.".into());
                }
                Event::InstallationFinished(Err(error)) => {
                    self.install_progress = None;
                    self.installing = None;
                    self.error = Some(error);
                }
                Event::AccountsLoaded(Ok(mut store)) => {
                    self.accounts_loaded = true;
                    if store.accounts.is_empty() {
                        if let Ok(account) = Account::offline(&self.settings.offline_username) {
                            store.add(account);
                            self.accounts = store;
                            self.save_accounts();
                            self.sync_offline_setting();
                            self.request_skin_for_selected();
                            ctx.request_repaint();
                            continue;
                        }
                    }
                    if store.selected.is_none() {
                        store.selected = store.accounts.first().map(|account| account.id.clone());
                    }
                    self.accounts = store;
                    self.sync_offline_setting();
                    self.request_skin_for_selected();
                }
                Event::AccountsLoaded(Err(error)) => {
                    self.accounts_loaded = true;
                    self.error = Some(error);
                }
                Event::AccountsSaved(Ok(())) => {}
                Event::AccountsSaved(Err(error)) => self.error = Some(error),
                Event::MicrosoftDeviceCode(code) => {
                    self.sign_in_state = SignInState::Waiting(code);
                    self.notice = None;
                }
                Event::MicrosoftSignedIn(Ok(account)) => {
                    self.sign_in_state = SignInState::Idle;
                    self.accounts.add(account.clone());
                    self.save_accounts();
                    self.request_skin(&account);
                    self.notice = Some(format!("Signed in as {}.", account.username));
                }
                Event::MicrosoftSignedIn(Err(error)) => {
                    self.sign_in_state = SignInState::Idle;
                    self.error = Some(error);
                }
                Event::AccountRemoved(Ok(id)) => {
                    self.accounts.remove(&id);
                    self.pending_account_delete = None;
                    self.sync_offline_setting();
                    self.request_skin_for_selected();
                    self.notice = Some("Account removed.".into());
                }
                Event::AccountRemoved(Err(error)) => self.error = Some(error),
                Event::SearchLoaded { request_id, result } => {
                    if request_id != self.search_request_id {
                        continue;
                    }
                    self.search_loading = false;
                    match result {
                        Ok(results) => {
                            self.search_total = results.total_hits;
                            self.search_results = results.hits;
                            self.search_error = None;
                            let hits = self.search_results.clone();
                            for hit in &hits {
                                if let Some(icon) = &hit.icon_url {
                                    self.request_image(
                                        format!("project:{}:icon", hit.project_id),
                                        ImageSource::Url(icon.clone()),
                                    );
                                }
                            }
                        }
                        Err(error) => {
                            self.search_results.clear();
                            self.search_total = 0;
                            self.search_error = Some(error);
                        }
                    }
                }
                Event::ProjectLoaded { key, result } => {
                    let mut images = Vec::new();
                    if let Some(view) = &mut self.project_view {
                        if view.id == key {
                            match result {
                                Ok(project) => {
                                    if let Some(icon) = &project.icon_url {
                                        images.push((
                                            format!("project:{}:icon", project.id),
                                            icon.clone(),
                                        ));
                                    }
                                    for (index, image) in project.gallery.iter().enumerate() {
                                        images.push((
                                            format!("project:{}:gallery:{index}", project.id),
                                            image.url.clone(),
                                        ));
                                    }
                                    view.project = Some(project);
                                    view.error = None;
                                }
                                Err(error) => view.error = Some(error),
                            }
                        }
                    }
                    for (image_key, url) in images {
                        self.request_image(image_key, ImageSource::Url(url));
                    }
                }
                Event::ProjectVersionsLoaded { key, result } => {
                    if let Some(view) = &mut self.project_view {
                        if view.id == key {
                            match result {
                                Ok(versions) => {
                                    view.versions = Some(versions);
                                    view.versions_error = None;
                                }
                                Err(error) => view.versions_error = Some(error),
                            }
                        }
                    }
                }
                Event::ContentPlanReady { request_id, result } => {
                    if request_id != self.plan_request_id {
                        continue;
                    }
                    self.plan_loading = false;
                    match result {
                        Ok(plan) => {
                            let folder = self.selected_instance.clone().unwrap_or_default();
                            let kind = plan
                                .files
                                .first()
                                .map(|file| file.kind)
                                .unwrap_or(self.content_tab);
                            self.pending_plan = Some(PendingPlan { folder, kind, plan });
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                Event::ContentProgress {
                    folder,
                    done,
                    total,
                    path,
                } => self.content_progress = Some((folder, done, total, path)),
                Event::ContentInstalled {
                    folder,
                    kind,
                    result,
                } => {
                    self.content_progress = None;
                    self.invalidate_content(&folder);
                    match result {
                        Ok(message) => self.notice = Some(message),
                        Err(error) => self.error = Some(error),
                    }
                    if let Some(instance) = self.selected().cloned() {
                        self.request_installed(&instance, kind);
                    }
                }
                Event::ContentListLoaded {
                    request_id,
                    folder,
                    kind,
                    result,
                } => {
                    let key = (folder, kind);
                    self.installed_loading.remove(&key);
                    if self.installed_requests.get(&key) == Some(&request_id) {
                        match result {
                            Ok(items) => {
                                self.installed.insert(key, items);
                            }
                            Err(error) => self.error = Some(error),
                        }
                    }
                }
                Event::ContentToggled(result) => {
                    self.pending_content_delete = None;
                    match result {
                        Ok(message) => self.notice = Some(message),
                        Err(error) => self.error = Some(error),
                    }
                    if let Some(folder) = self.selected_instance.clone() {
                        self.invalidate_content(&folder);
                    }
                }
                Event::UpdatesLoaded {
                    folder,
                    kind,
                    result,
                } => {
                    let key = (folder, kind);
                    self.updates_loading.remove(&key);
                    match result {
                        Ok(updates) => {
                            self.updates.insert(key, updates);
                        }
                        Err(error) => self.error = Some(error),
                    }
                }
                Event::ImageLoaded { key, result } => {
                    self.image_requests.remove(&key);
                    match result {
                        Ok((width, height, pixels)) => {
                            let image = egui::ColorImage::from_rgba_unmultiplied(
                                [width as usize, height as usize],
                                &pixels,
                            );
                            let texture =
                                ctx.load_texture(key.clone(), image, egui::TextureOptions::LINEAR);
                            self.textures.insert(key, texture);
                        }
                        Err(error) => {
                            tracing::warn!(%error, %key, "Could not load image");
                        }
                    }
                }
                Event::UrlOpened(Err(error)) => self.error = Some(error),
                Event::UrlOpened(Ok(())) => {}
                Event::GameState(state) => self.game_state = state,
                Event::GameLog(line) => {
                    if self.game_logs.len() == 500 {
                        self.game_logs.pop_front();
                    }
                    self.game_logs.push_back(line);
                }
            }
            ctx.request_repaint();
        }
    }

    pub(crate) fn sync_offline_setting(&mut self) {
        if let Some(account) = self.accounts.selected_account() {
            if account.kind == AccountKind::Offline
                && self.settings.offline_username != account.username
            {
                self.settings.offline_username = account.username.clone();
                self.persist();
            }
        }
    }

    pub(crate) fn request_skin_for_selected(&mut self) {
        if let Some(account) = self.selected_account() {
            self.request_skin(&account);
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let (r, g, b) = if crate::ui::theme::is_dark() {
            (16u8, 17u8, 20u8)
        } else {
            (240u8, 241u8, 245u8)
        };
        if self.settings.translucent {
            egui::Color32::from_rgba_unmultiplied(r, g, b, 0).to_normalized_gamma_f32()
        } else {
            egui::Color32::from_rgba_unmultiplied(r, g, b, 255).to_normalized_gamma_f32()
        }
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.handle_events(ctx);
        self.auto_requests();
        crate::ui::theme::set_dark(self.settings.dark_mode);
        crate::ui::theme::apply(
            ctx,
            self.settings.accent_color(),
            self.settings.ui_scale,
            self.settings.translucent,
        );
        if self.last_translucent != self.settings.translucent {
            ctx.send_viewport_cmd(egui::ViewportCommand::Transparent(
                self.settings.translucent,
            ));
            self.last_translucent = self.settings.translucent;
        }
        let narrow_window = ctx.input(|input| input.screen_rect.width()) < 760.0;
        let target_collapsed = self.settings.sidebar_collapsed || narrow_window;
        let target_width = if target_collapsed { 56.0 } else { 220.0 };
        let sidebar_width = if self.settings.animations {
            ctx.animate_value_with_time(egui::Id::new("sidebar-width"), target_width, 0.20)
        } else {
            target_width
        };
        let compact = sidebar_width < 140.0;
        let busy = self.install_progress.is_some();
        let account = self.selected_account();
        egui::SidePanel::left("sidebar")
            .exact_width(sidebar_width)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(crate::ui::theme::sidebar_bg())
                    .inner_margin(egui::Margin::same(8)),
            )
            .show(ctx, |ui| {
                ui.add_space(12.0);
                if !compact {
                    ui.horizontal_wrapped(|ui| {
                        if let Some(logo) = &self.logo {
                            let tint = if crate::ui::theme::is_dark() {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::BLACK
                            };
                            ui.add(
                                egui::Image::new((logo.id(), egui::vec2(26.0, 26.0))).tint(tint),
                            );
                        } else {
                            crate::ui::icons::mark(ui, 26.0);
                        }
                        ui.label(
                            egui::RichText::new("CLEOPATRA")
                                .size(16.0)
                                .strong()
                                .extra_letter_spacing(1.4),
                        );
                    });
                    ui.add_space(20.0);
                } else {
                    ui.vertical_centered(|ui| {
                        if let Some(logo) = &self.logo {
                            let tint = if crate::ui::theme::is_dark() {
                                egui::Color32::WHITE
                            } else {
                                egui::Color32::BLACK
                            };
                            ui.add(
                                egui::Image::new((logo.id(), egui::vec2(26.0, 26.0))).tint(tint),
                            );
                        } else {
                            crate::ui::icons::mark(ui, 26.0);
                        }
                    });
                    ui.add_space(16.0);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if compact {
                            ui.spacing_mut().item_spacing.y = 4.0;
                        }
                        let nav_top = ui.cursor().min.y;
                        let selected_index = Page::ALL
                            .iter()
                            .position(|(page, _, _)| *page == self.page)
                            .unwrap_or(0) as f32;
                        let marker_index = if self.settings.animations {
                            ctx.animate_value_with_time(
                                egui::Id::new("sidebar-selected-marker"),
                                selected_index,
                                0.12,
                            )
                        } else {
                            selected_index
                        };
                        let mut marker_left = ui.min_rect().left();
                        for (page, label, icon) in Page::ALL {
                            let selected = self.page == page;
                            let response = if compact {
                                ui.add_sized([32.0, 32.0], egui::SelectableLabel::new(selected, ""))
                            } else {
                                ui.add_sized(
                                    [ui.available_width(), 36.0],
                                    egui::SelectableLabel::new(selected, ""),
                                )
                            }
                            .on_hover_text(label);
                            let icon_rect = if compact {
                                egui::Rect::from_center_size(
                                    response.rect.center(),
                                    egui::vec2(14.0, 14.0),
                                )
                            } else {
                                egui::Rect::from_center_size(
                                    egui::pos2(
                                        response.rect.left() + 24.0,
                                        response.rect.center().y,
                                    ),
                                    egui::vec2(14.0, 14.0),
                                )
                            };
                            if !compact {
                                ui.painter().text(
                                    egui::pos2(
                                        response.rect.left() + 44.0,
                                        response.rect.center().y,
                                    ),
                                    egui::Align2::LEFT_CENTER,
                                    label,
                                    egui::FontId::proportional(14.0),
                                    if selected {
                                        crate::ui::theme::text()
                                    } else {
                                        crate::ui::theme::text_dim()
                                    },
                                );
                            }
                            marker_left = response.rect.left();
                            crate::ui::icons::draw(
                                ui,
                                icon,
                                icon_rect,
                                if selected {
                                    self.settings.accent_color()
                                } else {
                                    crate::ui::theme::text_dim()
                                },
                            );
                            if response.clicked() {
                                self.page = page;
                                self.project_view = None;
                            }
                        }
                        if !compact {
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(marker_left, nav_top + marker_index * 44.0),
                                    egui::vec2(2.0, 36.0),
                                ),
                                egui::CornerRadius::ZERO,
                                self.settings.accent_color(),
                            );
                        }
                    });
                if !compact {
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(env!("CARGO_PKG_VERSION"))
                                .size(12.0)
                                .color(crate::ui::theme::text_faint()),
                        );
                        if let Some(account) = &account {
                            ui.label(
                                egui::RichText::new(&account.username)
                                    .color(crate::ui::theme::text()),
                            );
                            ui.label(egui::RichText::new(account.label()).color(
                                if account.kind == AccountKind::Offline {
                                    crate::ui::theme::WARNING
                                } else {
                                    crate::ui::theme::SUCCESS
                                },
                            ));
                        } else {
                            ui.label(
                                egui::RichText::new("No account")
                                    .color(crate::ui::theme::text_faint()),
                            );
                        }
                        ui.label(
                            egui::RichText::new("Selected instance")
                                .color(crate::ui::theme::text_faint()),
                        );
                        ui.label(
                            egui::RichText::new(
                                self.selected()
                                    .map(|instance| instance.name.as_str())
                                    .unwrap_or("None"),
                            )
                            .color(crate::ui::theme::text()),
                        );
                        ui.add_space(12.0);
                    });
                }
            });
        egui::TopBottomPanel::bottom("status")
            .exact_height((28.0 * self.settings.ui_scale).max(28.0))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if !compact {
                        ui.label(
                            self.selected()
                                .map(|instance| instance.name.clone())
                                .unwrap_or_else(|| "No instance selected".into()),
                        );
                        ui.separator();
                    }
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    let state_color = match self.game_state {
                        GameState::Idle => crate::ui::theme::text_faint(),
                        GameState::Starting => crate::ui::theme::WARNING,
                        GameState::Running | GameState::Exited => crate::ui::theme::SUCCESS,
                        GameState::Crashed => crate::ui::theme::ERROR,
                    };
                    ui.painter()
                        .circle_filled(dot_rect.center(), 3.0, state_color);
                    ui.label(match self.game_state {
                        GameState::Idle => "Idle",
                        GameState::Starting => "Starting",
                        GameState::Running => "Running",
                        GameState::Exited => "Exited",
                        GameState::Crashed => "Crashed",
                    });
                    if !compact {
                        ui.separator();
                        ui.label(match (&self.install_progress, &self.content_progress) {
                            (Some((done, total, _)), _) => format!("Installing {done}/{total}"),
                            (_, Some((_, done, total, _))) => {
                                format!("Content {done}/{total}")
                            }
                            _ => "No active downloads".into(),
                        });
                    }
                    if let Some(error) = &self.error {
                        ui.separator();
                        ui.colored_label(crate::ui::theme::ERROR, error);
                    }
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(16.0);
                    ui.heading(
                        egui::RichText::new(match self.page {
                            Page::Home => "Home",
                            Page::Instances => "Instances",
                            Page::Modrinth => "Modrinth",
                            Page::Accounts => "Accounts",
                            Page::Downloads => "Downloads",
                            Page::Settings => "Settings",
                        })
                        .size(20.0),
                    );
                    ui.add_space(8.0);
                    let (rule, _) =
                        ui.allocate_exact_size(egui::vec2(32.0, 2.0), egui::Sense::hover());
                    ui.painter().rect_filled(
                        rule,
                        egui::CornerRadius::same(1),
                        crate::ui::theme::text_faint(),
                    );
                    ui.add_space(22.0);
                    match self.page {
                        Page::Home => crate::ui::home::home_page(self, ui, busy),
                        Page::Instances => crate::ui::instances::instances_page(self, ui, busy),
                        Page::Modrinth => crate::ui::modrinth::modrinth_page(self, ui, busy),
                        Page::Accounts => crate::ui::accounts::accounts_page(self, ui),
                        Page::Downloads => crate::ui::account_views::downloads_page(self, ui),
                        Page::Settings => crate::ui::account_views::settings_page(self, ui, busy),
                    }
                    if let Some(notice) = &self.notice {
                        ui.add_space(12.0);
                        ui.colored_label(crate::ui::theme::SUCCESS, notice);
                    }
                    if let Some(error) = &self.error {
                        ui.add_space(12.0);
                        crate::ui::components::error_banner(ui, error);
                    }
                });
        });
        crate::ui::modrinth::plan_dialog(self, ctx);
    }
}
