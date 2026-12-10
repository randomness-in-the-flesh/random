pub const MOB_DEATH_TEXT: &[&str] = &["died from a brutal attack."]; //died to a mob/boss
pub const DRYOUT_DEATH_TEXT: &[&str] = &["withered away slowly",""]; //died due to wither hunger ect
pub const SELF_ELIMINATION_DEATH_TEXT: &[&str] = &["ended their story.", "put out their last embers."]; // jumped off a cliff into lava ect
pub const OVERKILL_PREFIX_DATA: &[&str] = &[""]; // steamrolled in terms of equipment
pub const EQUAL_PREFIX_DATA: &[&str] = &["a loss in an equal battle"]; //equal in equipment
pub const SKILLDIFF_PREFIX_DATA: &[&str] = &["underdogged"]; //aggressor has worse equipment
pub const NOT_WEAPON_PREFIX_DATA: &[&str] = &["killed with something not meant to kill"]; //killed without a weapon
pub const GENERIC_SUFFIX_DATA: &[&str] = &["was killed", "was murdered"]; // generic suffix data for stuff not in list below
pub const AXE_SUFFIX_DATA: &[&str] = &["was beheaded", "was executed"]; // axe kill
pub const SWORD_SUFFIX_DATA: &[&str] = &["was butchered like a pig", "was quartered"]; // sword kill
pub const SHOVEL_PICKAXE_AND_HOE_SUFFIX_DATA: &[&str] =
    &["had their head bashed in", "was beat to death", "was beat with a garden tool", "had his skull caved in"]; // shovel pickaxe and hoe kill
pub const SHARP_STICK_SUFFIX_DATA: &[&str] = &["was turned into a kebab", "was run through", "was impaled", "was put on the stake for all to see"]; // kills with spears/tridents
pub const BOW_AND_CROSSBOW_SUFFIX_DATA: &[&str] = &[
    "was shot like a fish in a barrel",
    "was shot like a medival knight",
    "was domed",
    "was shown that they could not run"
];
]; // bow/crossbow kill
pub const MACE_SUFFIX_DATA: &[&str] = &[
    "was smashed into bits",
    "was bounced on like a trampoline",
    "was mauled"
]; //mace kill
pub const SPLASH_POTION_SUFFIX_DATA: &[&str] = &[
    "died from magical effects",
    "inhaled death in a bottle",
]; // pot kill

// suffix and prefix data is stiched together like this "{victim} got {prefix}, and {suffix} with {weapon name} by {aggressor}."
// text is stitched together like this: {victim} {text}
