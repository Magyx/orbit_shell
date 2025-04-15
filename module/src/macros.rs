#![allow(unused_macros)]
#[macro_export]
macro_rules! orbit_module {
    (
        name = $name:literal,
        spawn_on_startup = $spawn:literal,
        app = $app_ty:ty
        $(, commands = [$($cmd:literal),* $(,)?])?
        $(,)?
    ) => {
        $crate::orbit_module!(@generate
            name = $name,
            app = $app_ty,
            spawn = $spawn,
            $(commands = [$($cmd),*])?
        );
    };

    (
        name = $name:literal,
        app = $app_ty:ty
        $(, commands = [$($cmd:literal),* $(,)?])?
        $(,)?
    ) => {
        $crate::orbit_module!(@generate
            name = $name,
            app = $app_ty,
            spawn = false,
            $(commands = [$($cmd),*])?
        );
    };

    (@generate
        name = $name:literal,
        app = $app_ty:ty,
        spawn = $spawn:literal,
        $(commands = [$($cmd:literal),*])?
    ) => {
        mod __orbit_internal {
            use std::thread::JoinHandle;
            use iced_layershell::MultiApplication;
            use $crate::internal::{OrbitModuleSpec, ModuleManifest, ModuleHandle, AppModuleHandle, Relay, OrbitAdapter};

            pub struct ModuleInstance;

            impl OrbitModuleSpec for ModuleInstance {
                fn manifest(&self) -> ModuleManifest {
                    ModuleManifest {
                        name: $name.into(),
                        library: concat!($name, ".so").into(),
                        commands: vec![$($($cmd.to_string()),*)?],
                        spawn_on_startup: $spawn,
                    }
                }

                fn init_config(&self, cfg: &mut toml::Value) {
                    <$app_ty as $crate::OrbitModule>::init_config(cfg)
                }

                fn validate_config(&self, cfg: &toml::Value) -> Result<(), String> {
                    <$app_ty as $crate::OrbitModule>::validate_config(cfg)
                }

                fn spawn(&self, cfg: &toml::Value) -> (Box<dyn ModuleHandle>, JoinHandle<()>) {
                    let parsed = <$app_ty as $crate::OrbitApp>::parse_config(cfg).expect("Invalid config");
                    let (app, task) = <$app_ty as $crate::OrbitApp>::new(parsed);
                    let relay: Relay<<$app_ty as $crate::OrbitApp>::Message> = Relay::new();
                    let handle = AppModuleHandle::new(relay.sender().clone());

                    let joinhandle = std::thread::spawn(move || {
                        iced_layershell::build_pattern::daemon(
                            OrbitAdapter::<$app_ty>::namespace,
                            OrbitAdapter::<$app_ty>::update,
                            OrbitAdapter::<$app_ty>::view,
                            OrbitAdapter::<$app_ty>::remove_id,
                        )
                        .subscription(OrbitAdapter::<$app_ty>::subscription)
                        .settings(<$app_ty as $crate::OrbitApp>::main_settings())
                        .run_with(|| OrbitAdapter::new((app, task), relay))
                        .unwrap();
                    });

                    (Box::new(handle), joinhandle)
                }
            }

            #[unsafe(no_mangle)]
            pub unsafe fn create_module() -> Box<dyn $crate::internal::OrbitModuleSpec> {
                Box::new(ModuleInstance)
            }
        }
    };
}
