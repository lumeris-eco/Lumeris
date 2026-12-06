//! Module tree of the `group17` skills.

pub mod reg;
pub mod newskill {
    pub mod fl2_1 {
        pub mod a_storm_sword;
        pub mod armor_breaker;
        pub mod atk_up;
        pub mod fire_slash;
        pub mod gravity;
        pub mod sinkuha;
        pub mod two_hand_mastery;
    }
    pub mod fl2_2 {
        pub mod appeal;
        pub mod dark_vacuum;
        pub mod healing;
        pub mod holy_blade;
        pub mod ice_stab;
        pub mod rapier_mastery;
        pub mod shield_bash;
        pub mod shield_defence;
        pub mod strike_spear;
        pub mod two_spear_mastery;
    }
    pub mod fr1 {
        pub mod blow;
        pub mod brandish;
        pub mod charge_arrow;
        pub mod con_throw;
        pub mod hit_melee_up;
        pub mod l_avo_up;
        pub mod plurality_arrow;
        pub mod synthese;
        pub mod vital_attack;
    }
    pub mod fr2_2 {
        pub mod arrow_groove;
        pub mod blast_arrow;
        pub mod distance_arrow;
        pub mod earth_arrow;
        pub mod fire_arrow;
        pub mod l_hit_up;
        pub mod shot_stance;
        pub mod slow_arrow;
        pub mod water_arrow;
        pub mod wind_arrow;
    }
    pub mod item {
        pub mod wa_neutral;
    }
    pub mod newboss {
        pub mod b1;
        pub mod water_ball;
    }
    pub mod traveler {
        pub mod chain_lightning;
    }
}
pub mod passive {
    pub mod joint {
        pub mod gardener {
            pub mod topiary;
        }
    }
    pub mod spell {
        pub mod c1_0 {
            pub mod shaman {
                pub mod element_i_info;
            }
            pub mod warlock {
                pub mod suck_blood;
            }
            pub mod wizard {
                pub mod energy_excess;
                pub mod ma_ga_ni_info;
                pub mod man_avo_up;
                pub mod man_dam_up;
                pub mod man_hit_up;
            }
        }
        pub mod c2_1 {
            pub mod cabalist {
                pub mod all_rate_up;
                pub mod soul_steal;
            }
            pub mod druid {
                pub mod trance_spd_up;
                pub mod und_avo_up;
                pub mod und_dam_up;
                pub mod und_hit_up;
            }
        }
        pub mod c2_2 {
            pub mod bard {
                pub mod musical_dam_up;
            }
            pub mod necromancer {
                pub mod chgst_dam_up;
                pub mod lemures_atk_up;
                pub mod lemures_hp_up;
                pub mod lemures_matk_up;
            }
            pub mod sage {
                pub mod read_damup;
            }
        }
        pub mod c3_0 {
            pub mod cardinal {
                pub mod auto_heal;
            }
            pub mod forcemaster {
                pub mod plus_element;
            }
            pub mod soultaker {
                pub mod soul_taker_master;
            }
        }
    }
}
