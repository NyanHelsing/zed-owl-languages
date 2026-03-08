use zed_extension_api as zed;

struct OwlFunctionalSyntaxExtension;

impl zed::Extension for OwlFunctionalSyntaxExtension {
    fn new() -> Self {
        Self
    }
}

zed::register_extension!(OwlFunctionalSyntaxExtension);

