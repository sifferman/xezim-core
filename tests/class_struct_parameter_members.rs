//! A member of a packed-struct class parameter is a constant: it sizes
//! declarations in the class and takes the value of the default or of each
//! specialization's argument (§6.20.2, §7.2.1, §8.25).
fn elaborate(top_module_items: &str) -> xezim_core::ElaboratedModule {
    let source = format!(
        r#"
package config_pkg;
    typedef struct packed {{
        int unsigned InstructionWidth;
        int unsigned AddressWidth;
    }} config_t;
endpackage
class derived_types #(
    parameter config_pkg::config_t Cfg = '{{InstructionWidth: 128, AddressWidth: 64}}
);
    localparam int AddressWidthCopy = Cfg.AddressWidth;
    typedef logic [Cfg.AddressWidth-1:0] address_t;
    logic [Cfg.InstructionWidth-1:0] sized_by_member_value;
    logic [AddressWidthCopy-1:0] sized_by_localparam;
endclass
class localparam_only;
    localparam config_pkg::config_t Cfg = '{{InstructionWidth: 96, AddressWidth: 48}};
    localparam int AddressWidthCopy = Cfg.AddressWidth;
endclass
module top;
    localparam config_pkg::config_t ModuleCfg = '{{InstructionWidth: 32, AddressWidth: 16}};
{top_module_items}
endmodule
"#
    );
    xezim_core::parse_and_elaborate_multi(&[source], Some("top"), &[], &["top.sv".to_string()], &[])
        .expect("elaborate")
        .1
}

#[test]
fn class_property_widths_follow_members_of_the_default() {
    let design = elaborate("");
    let property_width = |name: &str| design.classes["derived_types"].properties[name].width;
    assert_eq!(property_width("sized_by_member_value"), 128);
    assert_eq!(property_width("sized_by_localparam"), 64);
}

#[test]
fn class_scope_constant_reads_members_of_the_default_or_argument() {
    let design = elaborate(
        r#"
    localparam int FromDefaultCfg = derived_types#()::AddressWidthCopy;
    localparam int FromParameterArgument = derived_types#(ModuleCfg)::AddressWidthCopy;
    localparam int FromPatternArgument =
        derived_types#('{InstructionWidth: 8, AddressWidth: 4})::AddressWidthCopy;
    localparam int FromLocalparamOnlyClass = localparam_only::AddressWidthCopy;
"#,
    );
    let parameter = |name: &str| design.parameters[name].to_u64();
    assert_eq!(parameter("FromDefaultCfg"), Some(64));
    assert_eq!(parameter("FromParameterArgument"), Some(16));
    assert_eq!(parameter("FromPatternArgument"), Some(4));
    assert_eq!(parameter("FromLocalparamOnlyClass"), Some(48));
}

#[test]
fn class_scope_typedef_is_sized_by_members_of_the_default_or_argument() {
    let design = elaborate(
        r#"
    derived_types#()::address_t from_default_cfg;
    derived_types#('{InstructionWidth: 8, AddressWidth: 4})::address_t from_pattern_argument;
    derived_types#(.Cfg('{InstructionWidth: 8, AddressWidth: 5}))::address_t from_named_argument;
"#,
    );
    let signal_width = |name: &str| design.signals[name].width;
    assert_eq!(signal_width("from_default_cfg"), 64);
    assert_eq!(signal_width("from_pattern_argument"), 4);
    assert_eq!(signal_width("from_named_argument"), 5);
}
