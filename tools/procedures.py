"""Reviewed procedure registry. AMK evidence cannot add executable cases."""

from dataclasses import dataclass

DEFAULT = "checkout.once.v1"


@dataclass(frozen=True)
class Procedure:
    slug: str
    title: str
    description: str
    keys: tuple[str, str]
    observations: tuple[str, str]
    counterexample: str
    cases: tuple[str, ...]

    @property
    def anchor(self):
        return f"examples/{self.cases[0]}.skytest.toml"


PROCEDURES = {
    DEFAULT: Procedure(
        "skyvektor-checkout-once",
        "One simulated checkout addition",
        "Validate one simulated addition against ambiguity, lost replies and missing attribution.",
        ("checkout.counter", "checkout.duplicate"),
        ("The counter advanced once.", "Replaying an operation did not dispatch."),
        "Two matching windows require a new selection. Hand Pay to the operator.",
        ("checkout", "ambiguous", "lost-reply", "unresolved"),
    ),
    "spanish.input.v1": Procedure(
        "skyvektor-spanish-input",
        "Spanish mock input",
        "Check Spanish composition in the mock comment field with password and layout refusal controls.",
        ("spanish.composition", "spanish.refusal"),
        (
            "The synthetic comment composed Spanish accents.",
            "Password and incompatible layout checks were denied.",
        ),
        "A password field or a different keyboard layout must stop the check. Never type on the host.",
        ("spanish",),
    ),
    "reply.recovery.v1": Procedure(
        "skyvektor-reply-recovery",
        "Mock reply attribution",
        "Compare attributed and unattributed checkout replies after an interruption in the simulator.",
        ("reply.attribution", "reply.uncertain"),
        (
            "The original effect was verified without a new dispatch.",
            "Missing attribution kept the operation unresolved.",
        ),
        "An increment without attribution must stay unresolved. No additional dispatch is permitted.",
        ("lost-reply", "unresolved"),
    ),
}
