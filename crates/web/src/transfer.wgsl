struct type_5 {
    member: vec4<f32>,
    member_1: vec4<f32>,
    member_2: vec4<f32>,
    member_3: vec4<f32>,
    member_4: vec4<f32>,
}

struct type_6 {
    member: type_5,
}

struct type_12 {
    member: vec4<f32>,
    member_1: vec4<f32>,
}

var<private> global: vec3<u32>;
@group(0) @binding(0) 
var<uniform> global_1: type_6;
@group(0) @binding(1) 
var global_2: texture_storage_2d<rgba32float,write>;
@group(0) @binding(2) 
var global_3: texture_storage_2d<rgba32float,write>;

fn function_() {
    var phi_1346_: bool;
    var phi_294_: u32;
    var phi_295_: f32;
    var phi_296_: f32;
    var phi_319_: vec2<f32>;
    var phi_322_: vec4<f32>;
    var phi_324_: u32;
    var phi_326_: vec4<f32>;
    var phi_328_: vec4<f32>;
    var phi_376_: bool;
    var phi_377_: bool;
    var phi_378_: bool;
    var phi_398_: bool;
    var phi_399_: bool;
    var phi_1361_: bool;
    var phi_416_: bool;
    var phi_1376_: bool;
    var phi_422_: f32;
    var phi_423_: f32;
    var phi_1391_: bool;
    var phi_1406_: bool;
    var phi_588_: bool;
    var phi_601_: bool;
    var phi_602_: bool;
    var phi_1421_: bool;
    var phi_821_: vec4<f32>;
    var phi_822_: vec4<f32>;
    var phi_823_: bool;
    var phi_824_: vec4<f32>;
    var phi_825_: vec4<f32>;
    var phi_826_: bool;
    var phi_830_: vec4<f32>;
    var phi_831_: vec4<f32>;
    var phi_832_: bool;
    var phi_833_: vec4<f32>;
    var phi_834_: vec4<f32>;
    var phi_835_: bool;
    var phi_854_: bool;
    var phi_988_: vec2<f32>;
    var phi_1002_: vec2<f32>;
    var phi_1003_: vec4<f32>;
    var phi_1004_: u32;
    var phi_1006_: vec2<f32>;
    var phi_1007_: vec4<f32>;
    var phi_1008_: u32;
    var phi_1009_: bool;
    var phi_1010_: bool;
    var phi_1011_: vec2<f32>;
    var phi_1012_: vec4<f32>;
    var phi_1013_: u32;
    var phi_1014_: bool;
    var phi_1015_: bool;
    var phi_1016_: bool;
    var phi_1018_: vec4<f32>;
    var phi_1019_: f32;
    var phi_1020_: f32;
    var phi_1021_: f32;
    var phi_1022_: f32;
    var phi_1023_: f32;
    var phi_1024_: f32;
    var phi_1025_: f32;
    var phi_1026_: f32;
    var phi_1027_: f32;
    var phi_1028_: f32;
    var phi_1029_: f32;
    var phi_1030_: f32;
    var phi_1031_: f32;
    var phi_1032_: f32;
    var phi_1034_: vec2<f32>;
    var phi_1035_: vec4<f32>;
    var phi_1036_: u32;
    var phi_1038_: vec4<f32>;
    var phi_1039_: vec4<f32>;
    var phi_1040_: bool;
    var phi_1041_: bool;
    var phi_1042_: bool;
    var phi_1043_: bool;
    var phi_1045_: vec4<f32>;
    var phi_1046_: f32;
    var phi_1047_: f32;
    var phi_1048_: f32;
    var phi_1049_: f32;
    var phi_1050_: f32;
    var phi_1051_: f32;
    var phi_1052_: f32;
    var phi_1053_: f32;
    var phi_1054_: f32;
    var phi_1055_: f32;
    var phi_1056_: f32;
    var phi_1057_: f32;
    var phi_1058_: f32;
    var phi_1059_: f32;
    var phi_320_: vec2<f32>;
    var phi_323_: vec4<f32>;
    var phi_325_: u32;
    var phi_329_: vec4<f32>;
    var phi_1061_: vec4<f32>;
    var phi_1062_: bool;
    var phi_1063_: bool;
    var phi_1064_: bool;
    var phi_1066_: bool;
    var phi_1067_: bool;
    var local: bool;
    var local_1: vec4<f32>;
    var phi_1072_: type_12;
    var local_2: bool;
    var local_3: bool;
    var local_4: bool;
    var local_5: bool;
    var local_6: bool;
    var local_7: bool;
    var local_8: bool;
    var local_9: bool;
    var local_10: vec4<f32>;
    var local_11: f32;
    var local_12: f32;
    var local_13: f32;
    var local_14: f32;
    var local_15: f32;
    var local_16: f32;
    var local_17: f32;
    var local_18: f32;
    var local_19: f32;
    var local_20: f32;
    var local_21: f32;
    var local_22: f32;
    var local_23: f32;
    var local_24: f32;
    var local_25: f32;
    var local_26: f32;
    var local_27: vec4<f32>;
    var local_28: vec4<f32>;
    var local_29: vec4<f32>;
    var local_30: vec2<f32>;
    var local_31: f32;
    var local_32: f32;
    var local_33: f32;
    var local_34: f32;
    var local_35: f32;
    var local_36: f32;
    var local_37: f32;
    var local_38: f32;
    var local_39: f32;
    var local_40: f32;
    var local_41: vec4<f32>;
    var phi_1227_: type_12;
    var local_42: bool;
    var local_43: vec4<f32>;
    var phi_1237_: type_12;
    var local_44: vec4<f32>;
    var local_45: vec4<f32>;
    var phi_1245_: type_12;
    var local_46: vec4<f32>;
    var phi_1256_: type_12;
    var phi_1261_: type_12;

    let _e48 = global;
    let _e50 = f32(_e48.x);
    let _e52 = f32(_e48.y);
    let _e56 = global_1.member.member[0u];
    if (_e50 >= _e56) {
    } else {
        let _e61 = global_1.member.member[1u];
        if (_e52 >= _e61) {
        } else {
            let _e68 = global_1.member.member_4[2u];
            let _e73 = global_1.member.member_4[3u];
            let _e84 = global_1.member.member_1[0u];
            let _e88 = global_1.member.member_1[1u];
            let _e92 = global_1.member.member_1[2u];
            let _e93 = sin(_e92);
            let _e94 = cos(_e92);
            let _e97 = select(_e94, 0f, (abs(_e94) < 0.0000001f));
            let _e98 = (_e84 * _e84);
            let _e99 = (1f - _e98);
            if (_e99 != _e99) {
                phi_1346_ = true;
            } else {
                phi_1346_ = (0f >= _e99);
            }
            let _e103 = phi_1346_;
            let _e105 = sqrt(select(_e99, 0f, _e103));
            let _e106 = (1f + _e105);
            let _e107 = (1f - _e105);
            let _e110 = ((_e88 - _e106) * (_e88 - _e107));
            let _e111 = (_e88 * _e88);
            let _e114 = (_e111 + ((_e98 * _e97) * _e97));
            let _e115 = (_e111 + _e98);
            let _e120 = ((_e115 * _e115) - (((_e98 * _e110) * _e93) * _e93));
            let _e124 = global_1.member.member[2u];
            let _e125 = ((((2f * ((_e50 + 0.5f) + _e68)) - _e56) / _e61) * _e124);
            let _e126 = (((_e61 - (2f * ((_e52 + 0.5f) + _e73))) / _e61) * _e124);
            let _e132 = (1f / sqrt(((1f + (_e125 * _e125)) + (_e126 * _e126))));
            let _e136 = global_1.member.member_2[1u];
            let _e137 = cos(_e136);
            let _e138 = sin(_e136);
            let _e142 = global_1.member.member_2[0u];
            let _e143 = cos(_e142);
            let _e144 = sin(_e142);
            let _e146 = (_e137 - (_e126 * _e138));
            let _e150 = (((_e125 * _e144) - (_e146 * _e143)) * _e132);
            let _e158 = (((_e125 * _e143) + (_e146 * _e144)) * _e132);
            let _e162 = global_1.member.member_2[2u];
            let _e166 = global_1.member.member_2[3u];
            let _e172 = (1f / sqrt(((1f - (_e162 * _e162)) - (_e166 * _e166))));
            let _e175 = ((_e166 * _e150) + (_e162 * _e158));
            let _e180 = (_e172 * (1f - ((_e172 * _e175) / (_e172 + 1f))));
            let _e185 = (-((-((_e138 + (_e126 * _e137))) * _e132)) * sqrt(_e114));
            let _e190 = (((_e180 * _e162) - _e158) * sqrt((_e120 / _e114)));
            let _e191 = (_e93 * _e190);
            let _e192 = (_e110 * _e114);
            let _e198 = (2f * _e84);
            let _e202 = (((sqrt((_e192 / _e120)) * _e172) * (1f - _e175)) + (((_e198 * _e88) * _e191) / _e120));
            let _e203 = (_e84 * _e202);
            let _e204 = (_e185 * _e185);
            let _e207 = (_e203 * _e203);
            let _e210 = (_e204 + ((_e97 * _e97) * ((_e190 * _e190) - _e207)));
            let _e212 = (_e190 - (_e203 * _e93));
            let _e214 = (_e210 + (_e191 * _e191));
            let _e217 = (3f * (_e204 + (_e212 * _e212)));
            let _e219 = ((2f * _e98) * _e210);
            let _e233 = global_1.member.member_4[1u];
            if (_e233 < 0.5f) {
                phi_294_ = 96u;
                phi_295_ = 0.48f;
                phi_296_ = 0.3f;
            } else {
                let _e235 = (_e233 < 1.5f);
                phi_294_ = select(320u, 160u, _e235);
                phi_295_ = select(0.17f, 0.32f, _e235);
                phi_296_ = select(0.1f, 0.19f, _e235);
            }
            let _e240 = phi_294_;
            let _e242 = phi_295_;
            let _e244 = phi_296_;
            let _e245 = (2f * _e207);
            let _e250 = (_e244 / sqrt(((_e214 + _e245) + (_e202 * _e202))));
            let _e251 = (1f / _e106);
            let _e255 = global_1.member.member_3[0u];
            let _e256 = (1f / _e255);
            let _e260 = global_1.member.member_3[1u];
            let _e261 = (1f / _e260);
            let _e262 = (_e207 - _e214);
            let _e267 = (_e251 * (_e262 + (_e251 * (_e217 - (_e219 * _e251)))));
            phi_319_ = vec2<f32>(0f, 0f);
            phi_322_ = vec4<f32>(((((_e180 * _e166) - _e150) * sqrt(_e192)) / _e111), (-(_e97) * _e185), -(_e190), (_e93 * _e185));
            phi_324_ = 0u;
            phi_326_ = vec4<f32>(0f, 0f, 0f, 0f);
            phi_328_ = vec4<f32>((1f / _e88), _e93, 0f, _e97);
            loop {
                let _e269 = phi_319_;
                let _e271 = phi_322_;
                let _e273 = phi_324_;
                let _e275 = phi_326_;
                let _e277 = phi_328_;
                local_10 = _e277;
                local_27 = _e277;
                local_28 = _e277;
                local_29 = _e277;
                local_30 = _e269;
                local_43 = _e275;
                local_44 = _e275;
                local_46 = _e275;
                let _e278 = (_e273 < _e240);
                if _e278 {
                    let _e279 = -(_e214);
                    let _e283 = (_e279 - ((_e245 * _e277.w) * _e277.w));
                    let _e289 = (_e277.x * (_e262 + (_e277.x * (_e217 - (_e219 * _e277.x)))));
                    let _e291 = (_e283 * _e277.y);
                    let _e293 = (_e283 * _e277.z);
                    let _e295 = ((_e283 + _e207) * _e277.w);
                    if (_e277.x >= _e256) {
                        if (_e271.x >= 0f) {
                            if (_e289 >= 0f) {
                                phi_376_ = (_e267 < 0f);
                            } else {
                                phi_376_ = true;
                            }
                            let _e303 = phi_376_;
                            phi_377_ = _e303;
                        } else {
                            phi_377_ = true;
                        }
                        let _e305 = phi_377_;
                        phi_378_ = _e305;
                    } else {
                        phi_378_ = true;
                    }
                    let _e307 = phi_378_;
                    if _e307 {
                        let _e311 = global_1.member.member_3[3u];
                        if (_e311 > 0.5f) {
                            if (_e275.x == 0f) {
                                phi_398_ = true;
                            } else {
                                phi_398_ = (_e311 > 1.5f);
                            }
                            let _e317 = phi_398_;
                            phi_399_ = _e317;
                        } else {
                            phi_399_ = false;
                        }
                        let _e319 = phi_399_;
                        let _e320 = (_e251 - _e277.x);
                        if (_e320 != _e320) {
                            phi_1361_ = true;
                        } else {
                            phi_1361_ = (0.000005f >= _e320);
                        }
                        let _e324 = phi_1361_;
                        let _e325 = select(_e320, 0.000005f, _e324);
                        if _e319 {
                            if (_e277.x >= _e261) {
                                phi_416_ = true;
                            } else {
                                phi_416_ = (_e271.x > 0f);
                            }
                            let _e330 = phi_416_;
                            if _e330 {
                                if (_e325 != _e325) {
                                    phi_1376_ = true;
                                } else {
                                    phi_1376_ = (_e277.x <= _e325);
                                }
                                let _e334 = phi_1376_;
                                phi_422_ = select(_e325, _e277.x, _e334);
                            } else {
                                phi_422_ = _e325;
                            }
                            let _e337 = phi_422_;
                            phi_423_ = _e337;
                        } else {
                            phi_423_ = _e325;
                        }
                        let _e339 = phi_423_;
                        let _e345 = (abs(_e271.x) + ((0.5f * _e250) * abs(_e289)));
                        if (_e345 != _e345) {
                            phi_1391_ = true;
                        } else {
                            phi_1391_ = (0.000000000001f >= _e345);
                        }
                        let _e350 = phi_1391_;
                        let _e352 = ((_e242 * _e339) / select(_e345, 0.000000000001f, _e350));
                        if (_e250 != _e250) {
                            phi_1406_ = true;
                        } else {
                            phi_1406_ = (_e352 <= _e250);
                        }
                        let _e356 = phi_1406_;
                        let _e357 = select(_e250, _e352, _e356);
                        let _e358 = (_e357 * _e357);
                        let _e359 = (_e271.x * _e357);
                        let _e361 = (_e271.y * _e357);
                        let _e363 = (_e271.z * _e357);
                        let _e365 = (_e271.w * _e357);
                        let _e374 = (0.125f * _e358);
                        let _e379 = ((_e277.x + (_e359 * 0.5f)) + (_e289 * _e374));
                        let _e382 = ((_e277.w + (_e365 * 0.5f)) + (_e295 * _e374));
                        let _e385 = (_e279 - ((_e245 * _e382) * _e382));
                        let _e390 = (_e379 * (_e262 + (_e379 * (_e217 - (_e219 * _e379)))));
                        let _e391 = (_e385 * ((_e277.y + (_e361 * 0.5f)) + (_e291 * _e374)));
                        let _e392 = (_e385 * ((_e277.z + (_e363 * 0.5f)) + (_e293 * _e374)));
                        let _e394 = ((_e385 + _e207) * _e382);
                        let _e399 = (0.5f * _e358);
                        let _e404 = ((_e277.x + _e359) + (_e390 * _e399));
                        let _e407 = ((_e277.w + _e365) + (_e394 * _e399));
                        let _e410 = (_e279 - ((_e245 * _e407) * _e407));
                        let _e428 = (_e358 * 0.16666667f);
                        let _e429 = ((_e289 + (_e390 * 2f)) * _e428);
                        let _e430 = ((_e291 + (_e391 * 2f)) * _e428);
                        let _e431 = ((_e293 + (_e392 * 2f)) * _e428);
                        let _e432 = ((_e295 + (_e394 * 2f)) * _e428);
                        let _e445 = (_e357 * 0.16666667f);
                        let _e446 = (((_e289 + (_e390 * 4f)) + (_e404 * (_e262 + (_e404 * (_e217 - (_e219 * _e404)))))) * _e445);
                        let _e447 = (((_e291 + (_e391 * 4f)) + (_e410 * ((_e277.y + _e361) + (_e391 * _e399)))) * _e445);
                        let _e448 = (((_e293 + (_e392 * 4f)) + (_e410 * ((_e277.z + _e363) + (_e392 * _e399)))) * _e445);
                        let _e449 = (((_e295 + (_e394 * 4f)) + ((_e410 + _e207) * _e407)) * _e445);
                        let _e450 = (_e359 + _e429);
                        let _e453 = (_e365 + _e432);
                        let _e454 = (_e277.x + _e450);
                        let _e455 = (_e277.w + _e453);
                        let _e462 = (_e446 * _e357);
                        let _e463 = (_e447 * _e357);
                        let _e464 = (_e448 * _e357);
                        let _e465 = (_e449 * _e357);
                        let _e466 = ((_e429 * 3f) - _e462);
                        let _e467 = ((_e430 * 3f) - _e463);
                        let _e468 = ((_e431 * 3f) - _e464);
                        let _e469 = ((_e432 * 3f) - _e465);
                        let _e474 = (_e462 - (_e429 * 2f));
                        let _e475 = (_e463 - (_e430 * 2f));
                        let _e476 = (_e464 - (_e431 * 2f));
                        let _e477 = (_e465 - (_e432 * 2f));
                        if _e319 {
                            if (_e277.w > 0f) {
                                phi_588_ = (_e455 > 0f);
                            } else {
                                phi_588_ = true;
                            }
                            let _e482 = phi_588_;
                            if _e482 {
                                if (_e277.w < 0f) {
                                    phi_601_ = (_e455 >= 0f);
                                } else {
                                    phi_601_ = false;
                                }
                                let _e486 = phi_601_;
                                phi_602_ = _e486;
                            } else {
                                phi_602_ = true;
                            }
                            let _e488 = phi_602_;
                            if _e488 {
                                let _e490 = (_e277.w / (_e277.w - _e455));
                                let _e504 = (_e490 - ((_e277.w + (_e490 * (_e365 + (_e490 * (_e469 + (_e490 * _e477)))))) / (_e365 + (_e490 * ((2f * _e469) + ((3f * _e490) * _e477))))));
                                let _e506 = select(_e504, 0f, (_e504 < 0f));
                                let _e508 = select(_e506, 1f, (_e506 > 1f));
                                let _e524 = (_e277.x + ((_e359 + ((_e466 + (_e474 * _e508)) * _e508)) * _e508));
                                if (_e524 >= _e261) {
                                    if (_e524 <= _e256) {
                                        let _e531 = (0.11270166f * _e508);
                                        let _e542 = (_e277.x + ((_e359 + ((_e466 + (_e474 * _e531)) * _e531)) * _e531));
                                        let _e549 = (2f * _e202);
                                        let _e550 = (_e84 * _e191);
                                        let _e554 = ((_e542 * (_e549 - (_e550 * _e542))) / ((1f - (_e106 * _e542)) * (1f - (_e107 * _e542))));
                                        let _e555 = (_e84 * (_e277.w + ((_e365 + ((_e469 + (_e477 * _e531)) * _e531)) * _e531)));
                                        let _e565 = (0.5f * _e508);
                                        let _e576 = (_e277.x + ((_e359 + ((_e466 + (_e474 * _e565)) * _e565)) * _e565));
                                        let _e586 = ((_e576 * (_e549 - (_e550 * _e576))) / ((1f - (_e106 * _e576)) * (1f - (_e107 * _e576))));
                                        let _e587 = (_e84 * (_e277.w + ((_e365 + ((_e469 + (_e477 * _e565)) * _e565)) * _e565)));
                                        let _e598 = (0.88729835f * _e508);
                                        let _e609 = (_e277.x + ((_e359 + ((_e466 + (_e474 * _e598)) * _e598)) * _e598));
                                        let _e619 = ((_e609 * (_e549 - (_e550 * _e609))) / ((1f - (_e106 * _e609)) * (1f - (_e107 * _e609))));
                                        let _e620 = (_e84 * (_e277.w + ((_e365 + ((_e469 + (_e477 * _e598)) * _e598)) * _e598)));
                                        let _e640 = ((_e357 * _e508) * 0.055555556f);
                                        let _e648 = global_1.member.member_1[3u];
                                        let _e653 = (_e524 * sqrt(_e524));
                                        let _e657 = ((1f - (3f * _e524)) + (_e198 * _e653));
                                        if (_e657 != _e657) {
                                            phi_1421_ = true;
                                        } else {
                                            phi_1421_ = (0f >= _e657);
                                        }
                                        let _e661 = phi_1421_;
                                        let _e669 = vec4<f32>((1f / _e524), ((_e648 + atan2((_e277.z + ((_e363 + ((_e468 + (_e476 * _e508)) * _e508)) * _e508)), (_e277.y + ((_e361 + ((_e467 + (_e475 * _e508)) * _e508)) * _e508)))) - (_e269.x + ((((_e84 * (_e554 + _e619)) * 5f) + ((_e84 * _e586) * 8f)) * _e640))), (sqrt(select(_e657, 0f, _e661)) / (_e202 + ((_e203 - _e191) * _e653))), (_e269.y + ((((((_e202 * ((1f / (_e542 * _e542)) + (_e555 * _e555))) + ((2f / _e542) * (_e202 + _e554))) + ((_e202 * ((1f / (_e609 * _e609)) + (_e620 * _e620))) + ((2f / _e609) * (_e202 + _e619)))) * 5f) + (((_e202 * ((1f / (_e576 * _e576)) + (_e587 * _e587))) + ((2f / _e576) * (_e202 + _e586))) * 8f)) * _e640)));
                                        phi_821_ = _e669;
                                        phi_822_ = _e669;
                                        phi_823_ = (_e275.x <= 0f);
                                    } else {
                                        phi_821_ = vec4<f32>();
                                        phi_822_ = _e275;
                                        phi_823_ = true;
                                    }
                                    let _e674 = phi_821_;
                                    let _e676 = phi_822_;
                                    let _e678 = phi_823_;
                                    phi_824_ = _e674;
                                    phi_825_ = _e676;
                                    phi_826_ = _e678;
                                } else {
                                    phi_824_ = vec4<f32>();
                                    phi_825_ = _e275;
                                    phi_826_ = true;
                                }
                                let _e680 = phi_824_;
                                let _e682 = phi_825_;
                                let _e684 = phi_826_;
                                phi_830_ = _e682;
                                phi_831_ = _e680;
                                phi_832_ = _e684;
                            } else {
                                phi_830_ = _e275;
                                phi_831_ = vec4<f32>();
                                phi_832_ = true;
                            }
                            let _e686 = phi_830_;
                            let _e688 = phi_831_;
                            let _e690 = phi_832_;
                            phi_833_ = _e686;
                            phi_834_ = _e688;
                            phi_835_ = _e690;
                        } else {
                            phi_833_ = _e275;
                            phi_834_ = vec4<f32>();
                            phi_835_ = true;
                        }
                        let _e692 = phi_833_;
                        let _e694 = phi_834_;
                        let _e696 = phi_835_;
                        if _e696 {
                            let _e697 = (_e454 >= _e251);
                            if _e697 {
                                phi_1006_ = vec2<f32>();
                                phi_1007_ = vec4<f32>();
                                phi_1008_ = u32();
                                phi_1009_ = false;
                                phi_1010_ = false;
                            } else {
                                let _e698 = (_e454 <= 0f);
                                if _e698 {
                                    phi_1002_ = vec2<f32>();
                                    phi_1003_ = vec4<f32>();
                                    phi_1004_ = u32();
                                } else {
                                    if _e319 {
                                        phi_854_ = true;
                                    } else {
                                        phi_854_ = (_e84 != 0f);
                                    }
                                    let _e701 = phi_854_;
                                    if _e701 {
                                        let _e712 = (_e277.x + ((_e359 + ((_e466 + (_e474 * 0.11270166f)) * 0.11270166f)) * 0.11270166f));
                                        let _e719 = (2f * _e202);
                                        let _e720 = (_e84 * _e191);
                                        let _e724 = ((_e712 * (_e719 - (_e720 * _e712))) / ((1f - (_e106 * _e712)) * (1f - (_e107 * _e712))));
                                        let _e725 = (_e84 * (_e277.w + ((_e365 + ((_e469 + (_e477 * 0.11270166f)) * 0.11270166f)) * 0.11270166f)));
                                        let _e745 = (_e277.x + ((_e359 + ((_e466 + (_e474 * 0.5f)) * 0.5f)) * 0.5f));
                                        let _e755 = ((_e745 * (_e719 - (_e720 * _e745))) / ((1f - (_e106 * _e745)) * (1f - (_e107 * _e745))));
                                        let _e756 = (_e84 * (_e277.w + ((_e365 + ((_e469 + (_e477 * 0.5f)) * 0.5f)) * 0.5f)));
                                        let _e777 = (_e277.x + ((_e359 + ((_e466 + (_e474 * 0.88729835f)) * 0.88729835f)) * 0.88729835f));
                                        let _e787 = ((_e777 * (_e719 - (_e720 * _e777))) / ((1f - (_e106 * _e777)) * (1f - (_e107 * _e777))));
                                        let _e788 = (_e84 * (_e277.w + ((_e365 + ((_e469 + (_e477 * 0.88729835f)) * 0.88729835f)) * 0.88729835f)));
                                        let _e807 = (_e357 * 0.055555556f);
                                        phi_988_ = vec2<f32>((_e269.x + ((((_e84 * (_e724 + _e787)) * 5f) + ((_e84 * _e755) * 8f)) * _e807)), (_e269.y + ((((((_e202 * ((1f / (_e712 * _e712)) + (_e725 * _e725))) + ((2f / _e712) * (_e202 + _e724))) + ((_e202 * ((1f / (_e777 * _e777)) + (_e788 * _e788))) + ((2f / _e777) * (_e202 + _e787)))) * 5f) + (((_e202 * ((1f / (_e745 * _e745)) + (_e756 * _e756))) + ((2f / _e745) * (_e202 + _e755))) * 8f)) * _e807)));
                                    } else {
                                        phi_988_ = _e269;
                                    }
                                    let _e816 = phi_988_;
                                    phi_1002_ = _e816;
                                    phi_1003_ = vec4<f32>((_e271.x + _e446), (_e271.y + _e447), (_e271.z + _e448), (_e271.w + _e449));
                                    phi_1004_ = (_e273 + 1u);
                                }
                                let _e824 = phi_1002_;
                                let _e826 = phi_1003_;
                                let _e828 = phi_1004_;
                                phi_1006_ = _e824;
                                phi_1007_ = _e826;
                                phi_1008_ = _e828;
                                phi_1009_ = !(_e698);
                                phi_1010_ = _e698;
                            }
                            let _e831 = phi_1006_;
                            let _e833 = phi_1007_;
                            let _e835 = phi_1008_;
                            let _e837 = phi_1009_;
                            let _e839 = phi_1010_;
                            phi_1011_ = _e831;
                            phi_1012_ = _e833;
                            phi_1013_ = _e835;
                            phi_1014_ = _e837;
                            phi_1015_ = _e697;
                            phi_1016_ = _e839;
                        } else {
                            phi_1011_ = vec2<f32>();
                            phi_1012_ = vec4<f32>();
                            phi_1013_ = u32();
                            phi_1014_ = false;
                            phi_1015_ = false;
                            phi_1016_ = false;
                        }
                        let _e841 = phi_1011_;
                        let _e843 = phi_1012_;
                        let _e845 = phi_1013_;
                        let _e847 = phi_1014_;
                        let _e849 = phi_1015_;
                        let _e851 = phi_1016_;
                        phi_1018_ = _e692;
                        phi_1019_ = _e357;
                        phi_1020_ = _e359;
                        phi_1021_ = _e361;
                        phi_1022_ = _e363;
                        phi_1023_ = _e365;
                        phi_1024_ = _e454;
                        phi_1025_ = _e466;
                        phi_1026_ = _e467;
                        phi_1027_ = _e468;
                        phi_1028_ = _e469;
                        phi_1029_ = _e474;
                        phi_1030_ = _e475;
                        phi_1031_ = _e476;
                        phi_1032_ = _e477;
                        phi_1034_ = _e841;
                        phi_1035_ = _e843;
                        phi_1036_ = _e845;
                        phi_1038_ = (_e277 + vec4<f32>(_e450, (_e361 + _e430), (_e363 + _e431), _e453));
                        phi_1039_ = _e694;
                        phi_1040_ = _e847;
                        phi_1041_ = _e849;
                        phi_1042_ = _e851;
                        phi_1043_ = !(_e696);
                    } else {
                        phi_1018_ = vec4<f32>();
                        phi_1019_ = f32();
                        phi_1020_ = f32();
                        phi_1021_ = f32();
                        phi_1022_ = f32();
                        phi_1023_ = f32();
                        phi_1024_ = f32();
                        phi_1025_ = f32();
                        phi_1026_ = f32();
                        phi_1027_ = f32();
                        phi_1028_ = f32();
                        phi_1029_ = f32();
                        phi_1030_ = f32();
                        phi_1031_ = f32();
                        phi_1032_ = f32();
                        phi_1034_ = vec2<f32>();
                        phi_1035_ = vec4<f32>();
                        phi_1036_ = u32();
                        phi_1038_ = vec4<f32>();
                        phi_1039_ = vec4<f32>();
                        phi_1040_ = false;
                        phi_1041_ = false;
                        phi_1042_ = false;
                        phi_1043_ = false;
                    }
                    let _e854 = phi_1018_;
                    let _e856 = phi_1019_;
                    let _e858 = phi_1020_;
                    let _e860 = phi_1021_;
                    let _e862 = phi_1022_;
                    let _e864 = phi_1023_;
                    let _e866 = phi_1024_;
                    let _e868 = phi_1025_;
                    let _e870 = phi_1026_;
                    let _e872 = phi_1027_;
                    let _e874 = phi_1028_;
                    let _e876 = phi_1029_;
                    let _e878 = phi_1030_;
                    let _e880 = phi_1031_;
                    let _e882 = phi_1032_;
                    let _e884 = phi_1034_;
                    let _e886 = phi_1035_;
                    let _e888 = phi_1036_;
                    let _e890 = phi_1038_;
                    let _e892 = phi_1039_;
                    let _e894 = phi_1040_;
                    let _e896 = phi_1041_;
                    let _e898 = phi_1042_;
                    let _e900 = phi_1043_;
                    phi_1045_ = _e854;
                    phi_1046_ = _e856;
                    phi_1047_ = _e858;
                    phi_1048_ = _e860;
                    phi_1049_ = _e862;
                    phi_1050_ = _e864;
                    phi_1051_ = _e866;
                    phi_1052_ = _e868;
                    phi_1053_ = _e870;
                    phi_1054_ = _e872;
                    phi_1055_ = _e874;
                    phi_1056_ = _e876;
                    phi_1057_ = _e878;
                    phi_1058_ = _e880;
                    phi_1059_ = _e882;
                    phi_320_ = _e884;
                    phi_323_ = _e886;
                    phi_325_ = _e888;
                    phi_329_ = _e890;
                    phi_1061_ = _e892;
                    phi_1062_ = _e894;
                    phi_1063_ = _e896;
                    phi_1064_ = _e898;
                    phi_1066_ = _e900;
                    phi_1067_ = !(_e307);
                } else {
                    phi_1045_ = vec4<f32>();
                    phi_1046_ = f32();
                    phi_1047_ = f32();
                    phi_1048_ = f32();
                    phi_1049_ = f32();
                    phi_1050_ = f32();
                    phi_1051_ = f32();
                    phi_1052_ = f32();
                    phi_1053_ = f32();
                    phi_1054_ = f32();
                    phi_1055_ = f32();
                    phi_1056_ = f32();
                    phi_1057_ = f32();
                    phi_1058_ = f32();
                    phi_1059_ = f32();
                    phi_320_ = vec2<f32>();
                    phi_323_ = vec4<f32>();
                    phi_325_ = u32();
                    phi_329_ = vec4<f32>();
                    phi_1061_ = vec4<f32>();
                    phi_1062_ = false;
                    phi_1063_ = false;
                    phi_1064_ = false;
                    phi_1066_ = false;
                    phi_1067_ = false;
                }
                let _e903 = phi_1045_;
                let _e905 = phi_1046_;
                let _e907 = phi_1047_;
                let _e909 = phi_1048_;
                let _e911 = phi_1049_;
                let _e913 = phi_1050_;
                let _e915 = phi_1051_;
                let _e917 = phi_1052_;
                let _e919 = phi_1053_;
                let _e921 = phi_1054_;
                let _e923 = phi_1055_;
                let _e925 = phi_1056_;
                let _e927 = phi_1057_;
                let _e929 = phi_1058_;
                let _e931 = phi_1059_;
                let _e933 = phi_320_;
                let _e935 = phi_323_;
                let _e937 = phi_325_;
                let _e939 = phi_329_;
                let _e941 = phi_1061_;
                let _e943 = phi_1062_;
                let _e945 = phi_1063_;
                let _e947 = phi_1064_;
                let _e949 = phi_1066_;
                let _e951 = phi_1067_;
                local = _e945;
                local_1 = _e903;
                local_2 = _e945;
                local_3 = _e947;
                local_4 = _e945;
                local_5 = !(_e278);
                local_6 = _e945;
                local_7 = _e949;
                local_8 = _e945;
                local_9 = _e951;
                local_11 = _e915;
                local_12 = _e925;
                local_13 = _e917;
                local_14 = _e907;
                local_15 = _e917;
                local_16 = _e925;
                local_17 = _e907;
                local_18 = _e927;
                local_19 = _e929;
                local_20 = _e931;
                local_21 = _e919;
                local_22 = _e921;
                local_23 = _e923;
                local_24 = _e909;
                local_25 = _e911;
                local_26 = _e913;
                local_31 = _e925;
                local_32 = _e917;
                local_33 = _e907;
                local_34 = _e925;
                local_35 = _e917;
                local_36 = _e907;
                local_37 = _e925;
                local_38 = _e917;
                local_39 = _e907;
                local_40 = _e905;
                local_41 = _e903;
                local_42 = _e945;
                local_45 = _e941;
                continue;
                continuing {
                    phi_319_ = _e933;
                    phi_322_ = _e935;
                    phi_324_ = _e937;
                    phi_326_ = _e903;
                    phi_328_ = _e939;
                    break if !(_e943);
                }
            }
            let _e955 = local;
            if _e955 {
                let _e957 = local_1;
                phi_1072_ = type_12(_e957, vec4<f32>(0f, 0f, 0f, -1f));
            } else {
                phi_1072_ = type_12();
            }
            let _e960 = phi_1072_;
            let _e962 = local_2;
            let _e964 = local_3;
            let _e965 = select(_e964, false, _e962);
            let _e967 = local_4;
            let _e969 = local_5;
            let _e972 = local_6;
            let _e974 = local_7;
            let _e977 = local_8;
            let _e979 = local_9;
            if _e965 {
                let _e982 = local_10;
                let _e985 = local_11;
                let _e987 = (_e982.x / (_e982.x - _e985));
                let _e989 = local_12;
                let _e992 = local_13;
                let _e996 = local_14;
                let _e1001 = local_15;
                let _e1005 = local_16;
                let _e1010 = local_17;
                let _e1013 = (_e987 - ((_e982.x + (_e987 * (_e996 + (_e987 * (_e992 + (_e987 * _e989)))))) / (_e1010 + (_e987 * ((2f * _e1001) + ((3f * _e987) * _e1005))))));
                let _e1015 = select(_e1013, 0f, (_e1013 < 0f));
                let _e1017 = select(_e1015, 1f, (_e1015 > 1f));
                let _e1019 = local_18;
                let _e1022 = local_19;
                let _e1025 = local_20;
                let _e1028 = local_21;
                let _e1031 = local_22;
                let _e1034 = local_23;
                let _e1040 = local_24;
                let _e1043 = local_25;
                let _e1046 = local_26;
                let _e1052 = local_27;
                let _e1054 = (_e1052.y + ((_e1040 + ((_e1028 + (_e1019 * _e1017)) * _e1017)) * _e1017));
                let _e1056 = local_28;
                let _e1058 = (_e1056.z + ((_e1043 + ((_e1031 + (_e1022 * _e1017)) * _e1017)) * _e1017));
                let _e1060 = local_29;
                let _e1062 = (_e1060.w + ((_e1046 + ((_e1034 + (_e1025 * _e1017)) * _e1017)) * _e1017));
                let _e1066 = global_1.member.member_1[3u];
                let _e1068 = local_30;
                let _e1071 = (0.11270166f * _e1017);
                let _e1073 = local_31;
                let _e1076 = local_32;
                let _e1080 = local_33;
                let _e1083 = (_e982.x + ((_e1080 + ((_e1076 + (_e1073 * _e1071)) * _e1071)) * _e1071));
                let _e1089 = (2f * _e202);
                let _e1090 = (_e84 * _e191);
                let _e1095 = (0.5f * _e1017);
                let _e1097 = local_34;
                let _e1100 = local_35;
                let _e1104 = local_36;
                let _e1107 = (_e982.x + ((_e1104 + ((_e1100 + (_e1097 * _e1095)) * _e1095)) * _e1095));
                let _e1118 = (0.88729835f * _e1017);
                let _e1120 = local_37;
                let _e1123 = local_38;
                let _e1127 = local_39;
                let _e1130 = (_e982.x + ((_e1127 + ((_e1123 + (_e1120 * _e1118)) * _e1118)) * _e1118));
                let _e1146 = local_40;
                let _e1150 = ((_e1066 - _e1068.x) - ((((_e84 * (((_e1083 * (_e1089 - (_e1090 * _e1083))) / ((1f - (_e106 * _e1083)) * (1f - (_e107 * _e1083)))) + ((_e1130 * (_e1089 - (_e1090 * _e1130))) / ((1f - (_e106 * _e1130)) * (1f - (_e107 * _e1130)))))) * 5f) + ((_e84 * ((_e1107 * (_e1089 - (_e1090 * _e1107))) / ((1f - (_e106 * _e1107)) * (1f - (_e107 * _e1107))))) * 8f)) * ((_e1146 * _e1017) * 0.055555556f)));
                let _e1151 = cos(_e1150);
                let _e1152 = sin(_e1150);
                let _e1159 = (1f / sqrt((((_e1054 * _e1054) + (_e1058 * _e1058)) + (_e1062 * _e1062))));
                let _e1171 = local_41;
                phi_1227_ = type_12(_e1171, vec4<f32>((((_e1151 * _e1054) - (_e1152 * _e1058)) * _e1159), (((_e1152 * _e1054) + (_e1151 * _e1058)) * _e1159), (_e1062 * _e1159), 0f));
            } else {
                phi_1227_ = _e960;
            }
            let _e1174 = phi_1227_;
            let _e1175 = select(select(_e969, false, _e967), false, _e965);
            let _e1178 = local_42;
            if _e1175 {
                let _e1182 = local_43;
                phi_1237_ = type_12(_e1182, vec4<f32>(0f, 0f, 0f, -2f));
            } else {
                phi_1237_ = type_12();
            }
            let _e1185 = phi_1237_;
            let _e1186 = select(select(select(_e974, false, _e972), false, _e965), false, _e1175);
            if _e1186 {
                let _e1190 = local_44;
                let _e1192 = local_45;
                phi_1245_ = type_12(_e1190, _e1192);
            } else {
                phi_1245_ = _e1174;
            }
            let _e1195 = phi_1245_;
            let _e1196 = select(select(select(_e1178, true, _e965), false, _e1175), true, _e1186);
            let _e1198 = select(select(select(select(select(_e979, false, _e977), false, _e965), false, _e1175), false, _e1186), false, _e1196);
            if _e1198 {
                let _e1200 = local_46;
                phi_1256_ = type_12(_e1200, vec4<f32>(0f, 0f, 0f, -1f));
            } else {
                phi_1256_ = _e1195;
            }
            let _e1203 = phi_1256_;
            if select(_e1196, true, _e1198) {
                phi_1261_ = _e1203;
            } else {
                phi_1261_ = _e1185;
            }
            let _e1206 = phi_1261_;
            let _e1211 = vec2<i32>(bitcast<i32>(_e48.x), bitcast<i32>(_e48.y));
            textureStore(global_2, _e1211, _e1206.member);
            textureStore(global_3, _e1211, _e1206.member_1);
        }
    }
    return;
}

@compute @workgroup_size(8, 8, 1) 
fn transfer_compute(@builtin(global_invocation_id) param: vec3<u32>) {
    global = param;
    function_();
}
