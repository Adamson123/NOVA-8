use dioxus::prelude::*;

#[component]
pub fn PrimaryButton(
    label: String,
    onclick: EventHandler<MouseEvent>,
    #[props(default = false)] disabled: bool, // Optional prop with a default value
) -> Element {
    rsx! {
        button {
            class: "px-4 py-2 bg-red-500 hover:bg-blue-500 disabled:opacity-50 text-white font-medium rounded-lg transition cursor-pointer",
            disabled: disabled,
            onclick: move |evt| onclick.call(evt),
            "{label}"
        }
    }
}
