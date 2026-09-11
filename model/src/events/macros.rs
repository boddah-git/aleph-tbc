#[macro_export]
macro_rules! define_events {
    (
        $(
            $variant:ident
            => $method:ident
            => $data:ident
            => $target:ident $(($target_field:ident))?
            {
                $($field:ident : $ty:ty),* $(,)?
            }
        ),* $(,)?
    ) => {
        // =========================
        // Event target
        // =========================

        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            Hash,
        )]
        pub enum EventTarget {
            Combatant($crate::combatant::CombatantId),
            Global,
        }

        // =========================
        // Event enum
        // =========================

        #[derive(
            Debug,
            Clone,
            serde::Serialize,
            serde::Deserialize,
            strum::EnumDiscriminants,
        )]
        #[strum_discriminants(name(EventType))]
        #[strum_discriminants(derive(
            serde::Serialize,
            serde::Deserialize,
            Hash,
        ))]
        pub enum Event {
            $(
                $variant($data),
            )*
        }

        // =========================
        // Event data
        // =========================

        $(
            #[derive(
                Debug,
                Clone,
                serde::Serialize,
                serde::Deserialize,
            )]
            pub struct $data {
                $(pub $field: $ty),*
            }
        )*

        // =========================
        // Event target
        // =========================

        impl Event {
            pub fn target(&self) -> EventTarget {
                match self {
                    $(
                        Event::$variant(data) => {
                            define_events!(
                                @target
                                $target
                                $(($target_field))?
                                data
                            )
                        }
                    )*
                }
            }
        }

        // =========================
        // Event builder
        // =========================

        impl EventListBuilder {
            $(
                pub fn $method(self, $($field: $ty),*) -> Self {
                    self.add(Event::$variant(
                        $data {
                            $($field),*
                        }
                    ))
                }
            )*
        }
    };

    // =========================
    // Target helpers
    // =========================

    (@target global $data:ident) => {
        {
            let _ = $data;
            EventTarget::Global
        }
    };

    (@target target ($field:ident) $data:ident) => {
        EventTarget::Combatant($data.$field)
    };
}
