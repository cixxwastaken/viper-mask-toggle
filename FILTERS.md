# Bone filters in GTA VI 1.0.2.1

Read 12-27 from the running game: its filter dictionary holds 263 filter hashes, sorted. These 64
match joaat hashes of names from GTA V / RDR2 naming; the rest are unnamed. Use a name (or its
hash as `0x...`) as `anim_filter`. A hash the game doesn't have plays the whole body.

| hash | name |
|---|---|
| `0x4faf5930` | `arms_filter` |
| `0x72874a75` | `bodyonly_filter` |
| `0x67b52a94` | `bonemask_armonly_l` |
| `0xe0d61cdc` | `bonemask_armonly_r` |
| `0xbd702808` | `bonemask_arms` |
| `0x55675614` | `bonemask_bodyonly` |
| `0x5dd02ec7` | `bonemask_head_neck_and_arms` |
| `0xbd60b513` | `bonemask_head_neck_and_l_arm` |
| `0xe9bb04a9` | `bonemask_head_neck_and_r_arm` |
| `0x2992a656` | `bonemask_headonly` |
| `0xcbb7f408` | `bonemask_no_arm_l` |
| `0x29ad2ff9` | `bonemask_no_arm_r` |
| `0x6708bc51` | `bonemask_no_arms` |
| `0x16164130` | `bonemask_no_head` |
| `0x551951cc` | `bonemask_spine_feathered` |
| `0xb1e56b80` | `bonemask_spineonly` |
| `0xd89921ae` | `bonemask_upperonly` |
| `0x16f1d420` | `botharms_filter` |
| `0x6c2dd2b3` | `botharms_nospine_filter` |
| `0x7877fbd0` | `face_full` |
| `0x37e9f048` | `face_lower` |
| `0x0b6ecdb5` | `face_upper` |
| `0x64c7d767` | `grip_l_arm_feathered_filter` |
| `0xdba69d18` | `grip_l_only_filter` |
| `0xcf54cf24` | `grip_r_arm_feathered_filter` |
| `0xb455ba3a` | `grip_r_only_filter` |
| `0x7ac57aa7` | `gripneckonlygrip` |
| `0x790d74a2` | `headandneckonly_filter` |
| `0x83f51bcb` | `headneckandarms_filter` |
| `0xd7180f1b` | `headneckandleftarm_filter` |
| `0x48e471a3` | `headneckandrightarm_filter` |
| `0xc47a6fcf` | `headonly_filter` |
| `0x154d00f2` | `leftarm_nospine_filter` |
| `0xb785e4bb` | `leftarmonly_filter` |
| `0x7e26a32d` | `lefthand_fingers_filter` |
| `0x59bd5af0` | `leftlegonly_filter` |
| `0xcf7c3b18` | `legsonly_filter` |
| `0x22d49b65` | `lowerbody_filter` |
| `0xffab77af` | `lowerbody_with_root_filter` |
| `0xae170c1e` | `moveronly_filter` |
| `0xc27a99a5` | `noleftarm_filter` |
| `0xcdde1865` | `nolefthand_filter` |
| `0x4e02fc7b` | `noleftleg_filter` |
| `0x30dfe311` | `nomover_filter` |
| `0xd5cf8e06` | `norightarm_filter` |
| `0xb554291d` | `norighthand_filter` |
| `0x6e7558cb` | `norightleg_filter` |
| `0xa5e18209` | `noroot_filter` |
| `0x72bc0f25` | `rightarm_nospine_filter` |
| `0x78ca2a46` | `rightarmonly_filter` |
| `0xe283691e` | `righthand_fingers_filter` |
| `0x33c3e57d` | `rightlegonly_filter` |
| `0x16fcaafa` | `root_filter` |
| `0x48eba8c5` | `rootonly_filter` |
| `0x503c54e9` | `rootupperbody_filter` |
| `0x0621b436` | `spinefeathered_filter` |
| `0x012c7328` | `spineonly_filter` |
| `0x35b1d869` | `upperbody_filter` |
| `0xfd429037` | `upperbodyandik_filter` |
| `0x0fcdd409` | `upperbodyfeathered_filter` |
| `0x9b600b1d` | `upperbodyfixup_filter` |
| `0x0146886a` | `upperbodynoarms_filter` |
| `0xa2d3a818` | `upperbodynomover_filter` |
| `0x86f1ac81` | `upperonly_filter` |
