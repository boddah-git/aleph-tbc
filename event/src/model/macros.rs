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
            Combatant(game_core::ids::CombatantId),
            Global,
        }

        // =========================
        // Event enum
        // =========================

        #[derive(
            Debug,
            Clone,
            strum::EnumDiscriminants
        )]
        #[strum_discriminants(name(EventType))]
        #[strum_discriminants(derive(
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
                Clone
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

        impl crate::model::builder::EventListBuilder {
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
