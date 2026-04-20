#[macro_export]
macro_rules! define_events {
    (
        $(
            $variant:ident => $method:ident => $data:ident {
                $($field:ident : $ty:ty),* $(,)?
            }
        ),* $(,)?
    ) => {
        // =========================
        // Event enum
        // =========================
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, EnumDiscriminants)]
        #[strum_discriminants(name(EventType))]
        #[strum_discriminants(derive(serde::Serialize, serde::Deserialize, Hash))]
        pub enum Event {
            $(
                $variant($data),
            )*
        }

        // =========================
        // Data structs
        // =========================
        $(
            #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
            pub struct $data {
                $(pub $field: $ty),*
            }
        )*

        // =========================
        // Builder methods
        // =========================
        impl EventListBuilder {
            $(
                pub fn $method(self, $($field: $ty),*) -> Self {
                    self.add(Event::$variant(
                        $data { $($field),* }
                    ))
                }
            )*
        }
    };
}
