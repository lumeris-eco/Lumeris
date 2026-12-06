//! Module tree of the `group16` skills.

pub mod reg;
pub mod passive {
    pub mod backpackers {
        pub mod c2_1 {
            pub mod blacksmith {
                pub mod sto_avo_up;
                pub mod sto_dam_up;
                pub mod sto_hit_up;
            }
            pub mod explorer {
                pub mod boost_hp;
                pub mod ins_avo_up;
                pub mod ins_dam_up;
                pub mod ins_hit_up;
                pub mod trap_dam_up;
            }
            pub mod trader {
                pub mod agi_dex_up_one;
                pub mod bag_cap_damup;
                pub mod bag_dam_up;
                pub mod boost_critical;
                pub mod connection;
                pub mod hum_heal_rate_up;
                pub mod human_info;
                pub mod trust;
            }
        }
        pub mod c2_2 {
            pub mod gambler {
                pub mod bad_lucky;
            }
            pub mod machinery {
                pub mod robot_atk_up;
                pub mod robot_dam_up;
                pub mod robot_def_up;
                pub mod robot_hit_up;
                pub mod robot_hp_up;
                pub mod robot_rec_up;
            }
        }
        pub mod c3_0 {
            pub mod harvest {
                pub mod harvest_master;
            }
            pub mod royaldealer {
                pub mod dealer_skill;
                pub mod lucky_goddess;
            }
            pub mod stryder {
                pub mod treasure_master;
            }
        }
    }
    pub mod fighter {
        pub mod c1_0 {
            pub mod fencer {
                pub mod guard_up;
            }
            pub mod scout {
                pub mod short_sword_mastery;
                pub mod throw_mastery;
                pub mod throw_range_up;
            }
        }
        pub mod c2_1 {
            pub mod assassin {
                pub mod avoid_up;
                pub mod claw_mastery;
                pub mod con_claw;
                pub mod cri_dam_up;
                pub mod poison_rate_up;
                pub mod poison_regi_up;
            }
            pub mod blademaster {
                pub mod p_berserk;
            }
            pub mod knight {
                pub mod con_spear;
            }
            pub mod striker {
                pub mod bird_dam_up;
                pub mod chgst_arr_dam_up;
                pub mod dog_hp_up;
            }
        }
        pub mod c2_2 {
            pub mod bountyhunter {
                pub mod con_sword;
            }
            pub mod command {
                pub mod hand_gun_dam_up;
                pub mod hum_avo_up;
                pub mod martial_art_dam_up;
            }
            pub mod darkstalker {
                pub mod chgst_swo_dam_up;
                pub mod dark_protect;
                pub mod ele_avo_up;
                pub mod ele_dam_up;
                pub mod ele_hit_up;
                pub mod hp_down_to_dam_up;
                pub mod necro_resu;
            }
            pub mod gunner {
                pub mod cqb;
                pub mod gun_hit_up;
                pub mod rifle_gun_dam_up;
            }
        }
        pub mod c3_0 {
            pub mod eraser {
                pub mod eraser_master;
                pub mod poison_master;
            }
            pub mod gladiator {
                pub mod ken_sei;
                pub mod sewaibu;
                pub mod sword_master;
                pub mod volunteers;
            }
            pub mod guardian {
                pub mod hatred_up;
                pub mod reflection_shield;
                pub mod spear_master;
            }
            pub mod hawkeye {
                pub mod hawkeye_master;
                pub mod miss_revenge;
                pub mod nooheito;
            }
        }
    }
    pub mod joint {
        pub mod breeder {
            pub mod biology;
            pub mod grow_up;
            pub mod lion_power;
            pub mod reins;
        }
        pub mod gardener {
            pub mod gaden_master;
            pub mod gardening;
            pub mod moog_coal_up;
        }
    }
}
