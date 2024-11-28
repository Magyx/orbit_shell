#![allow(unused_macros)]
#[macro_export]
macro_rules! orbit_module {
    (@unwrap_or_false $val:literal) => {
        $val
    };
    (@unwrap_or_false) => {
        false
    };

    (@vec_of_strings $($cmd:literal),*) => {
        vec![$($cmd.to_string()),*]
    };
    (@vec_of_strings) => {
        Vec::new()
    };

    (
        name     = $name:literal,
        app      = $app_ty:ty
        $(, spawn_on_startup = $spawn:literal )?
        $(, commands = [$($cmd:literal),* $(,)?] )?
        $(,)?
    ) => {
        mod __orbit_internal {
            use iced_layershell::MultiApplication;
            use std::thread::JoinHandle;
            use $crate::internal::{
                AppModuleHandle, ModuleHandle, ModuleManifest, OrbitAdapter, OrbitModuleSpec, Relay,
            };

            pub struct ModuleInstance;

            impl OrbitModuleSpec for ModuleInstance {
                fn manifest(&self) -> ModuleManifest {
                    ModuleManifest {
                        name: $name.into(),
                        library: concat!($name, ".so").into(),
                        spawn_on_startup: $crate::orbit_module!(@unwrap_or_false $($spawn)?),
                        commands: $crate::orbit_module!(@vec_of_strings $($($cmd),*)?),
                    }
                }

                fn init_config(&self, cfg: &mut serde_yaml::Value) {
                    <$app_ty as $crate::OrbitModule>::init_config(cfg)
                }

                fn validate_config(&self, cfg: &serde_yaml::Value) -> Result<(), String> {
                    <$app_ty as $crate::OrbitModule>::validate_config(cfg)
                }

                fn spawn(&self, cfg: &serde_yaml::Value) -> (Box<dyn ModuleHandle>, JoinHandle<()>) {
                    let parsed =
                        <$app_ty as $crate::OrbitApp>::parse_config(cfg).expect("Invalid config");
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
