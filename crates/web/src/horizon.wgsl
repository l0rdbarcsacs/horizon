struct type_5 {
    member: vec4<f32>,
    member_1: vec4<f32>,
    member_2: vec4<f32>,
    member_3: vec4<f32>,
    member_4: vec4<f32>,
    member_5: vec4<f32>,
    member_6: array<vec4<f32>, 6>,
}

struct type_6 {
    member: type_5,
}

struct type_16 {
    member: vec4<f32>,
    member_1: vec4<f32>,
}

struct FragmentOutput {
    @location(0) member: vec4<f32>,
    @location(1) member_1: vec4<f32>,
}

var<private> global: vec4<f32>;
@group(0) @binding(0) 
var<uniform> global_1: type_6;
@group(0) @binding(1) 
var global_2: texture_2d<f32>;
@group(0) @binding(2) 
var global_3: texture_2d<f32>;
@group(0) @binding(3) 
var global_4: texture_2d<f32>;
@group(0) @binding(4) 
var global_5: texture_2d<f32>;
var<private> global_6: vec4<f32>;
var<private> global_7: vec4<f32>;
var<private> global_8: vec4<f32>;
@group(0) @binding(1) 
var global_9: texture_2d<f32>;
var<private> global_10: vec4<f32>;
var<private> global_11: u32;
var<private> global_12: vec4<f32> = vec4<f32>(0f, 0f, 0f, 1f);
@group(0) @binding(1) 
var global_13: texture_2d<f32>;
@group(0) @binding(2) 
var global_14: texture_2d<f32>;
@group(0) @binding(3) 
var global_15: texture_2d<f32>;
@group(0) @binding(4) 
var global_16: texture_2d<f32>;
@group(0) @binding(5) 
var global_17: texture_2d<f32>;
var<private> global_18: vec4<f32>;

fn function_(param_7: f32, param_8: f32) -> f32 {
    let _e393 = (param_7 + 17f);
    let _e394 = (_e393 * 0.1031f);
    let _e396 = (_e394 - floor(_e394));
    let _e398 = ((param_8 + 43f) * 0.103f);
    let _e400 = (_e398 - floor(_e398));
    let _e401 = (_e393 * 0.0973f);
    let _e403 = (_e401 - floor(_e401));
    let _e411 = (((_e396 * (_e400 + 33.33f)) + (_e400 * (_e403 + 33.33f))) + (_e403 * (_e396 + 33.33f)));
    let _e416 = (((_e396 + _e400) + (2f * _e411)) * (_e403 + _e411));
    return (_e416 - floor(_e416));
}

fn function_1(param_9: f32, param_10: f32, param_11: f32) -> f32 {
    let _e394 = floor(param_9);
    let _e395 = floor(param_10);
    let _e396 = (_e395 + 1f);
    let _e398 = select(_e396, 0f, (_e396 == param_11));
    let _e399 = (param_9 - _e394);
    let _e403 = ((_e399 * _e399) * (3f - (2f * _e399)));
    let _e404 = (param_10 - _e395);
    let _e409 = function_(_e394, _e395);
    let _e410 = (1f - _e403);
    let _e412 = (_e394 + 1f);
    let _e413 = function_(_e412, _e395);
    let _e415 = ((_e409 * _e410) + (_e413 * _e403));
    let _e416 = function_(_e394, _e398);
    let _e418 = function_(_e412, _e398);
    return (_e415 + ((((_e416 * _e410) + (_e418 * _e403)) - _e415) * ((_e404 * _e404) * (3f - (2f * _e404)))));
}

fn function_2(param_12: f32) -> vec3<f32> {
    var phi_25612_: bool;

    if (param_12 != param_12) {
        phi_25612_ = true;
    } else {
        phi_25612_ = (0.1f >= param_12);
    }
    let _e395 = phi_25612_;
    let _e396 = select(param_12, 0.1f, _e395);
    let _e399 = (exp2((5.799634f / _e396)) - 1f);
    let _e403 = (exp2((7.9348226f / _e396)) - 1f);
    return vec3<f32>((55f / _e399), ((7.1499996f / _e399) + (103.53f / _e403)), (((2.75f / _e399) + (19.039999f / _e403)) + (249.1f / (exp2((10.459538f / _e396)) - 1f))));
}

fn function_3(param_13: f32, param_14: f32, param_15: f32, param_16: f32, param_17: f32) -> f32 {
    var phi_25659_: bool;
    var phi_25674_: bool;
    var phi_1681_: f32;

    let _e397 = (1.48f - (param_17 * param_15));
    if (_e397 != _e397) {
        phi_25659_ = true;
    } else {
        phi_25659_ = (0f >= _e397);
    }
    let _e401 = phi_25659_;
    let _e402 = select(_e397, 0f, _e401);
    if (_e402 != _e402) {
        phi_25674_ = true;
    } else {
        phi_25674_ = (1f <= _e402);
    }
    let _e406 = phi_25674_;
    let _e407 = select(_e402, 1f, _e406);
    let _e411 = ((_e407 * _e407) * (3f - (2f * _e407)));
    if (_e411 <= 0f) {
        phi_1681_ = 0f;
    } else {
        let _e418 = function_1(((param_13 * param_15) + param_16), ((param_14 - floor(param_14)) * param_16), param_16);
        phi_1681_ = (_e411 * (_e418 - 0.5f));
    }
    let _e422 = phi_1681_;
    return _e422;
}

fn function_4(param_18: f32, param_19: f32, param_20: f32, param_21: f32, param_22: f32) -> f32 {
    var phi_25528_: bool;
    var phi_25572_: bool;
    var phi_25587_: bool;
    var phi_25557_: f32;
    var phi_1636_: f32;
    var phi_1646_: f32;

    let _e399 = ((param_19 - (param_20 * 0.15915494f)) + (0.13f * param_18));
    let _e403 = (param_21 * (1f + (0.12f * abs(param_20))));
    let _e404 = function_3(param_18, _e399, 5.7f, 17f, _e403);
    let _e408 = ((_e399 + (0.013f * _e404)) + (0.004f * param_20));
    let _e411 = function_3((param_18 + (0.055f * _e404)), _e408, 12.9f, 43f, _e403);
    let _e414 = ((param_18 + (0.063f * _e404)) * 7.5f);
    let _e417 = ((_e408 - floor(_e408)) * 24f);
    let _e418 = floor(_e414);
    let _e420 = floor(_e417);
    let _e421 = function_((_e418 + 37f), _e420);
    let _e422 = (_e421 - 0.5f);
    let _e426 = (((_e414 - _e418) - 0.5f) + (0.14f * _e422));
    let _e430 = (((_e417 - _e420) - 0.5f) - (0.12f * _e422));
    let _e435 = (1f - (5.6f * ((_e426 * _e426) + (_e430 * _e430))));
    if (_e435 != _e435) {
        phi_25528_ = true;
    } else {
        phi_25528_ = (0f >= _e435);
    }
    let _e439 = phi_25528_;
    let _e440 = select(_e435, 0f, _e439);
    let _e443 = (((3.7f * _e422) * _e440) * _e440);
    let _e453 = ((2f * _e443) / (1f + (_e443 * _e443)));
    let _e460 = (((param_18 + (0.082f * _e404)) + (0.034f * _e411)) + (((_e430 + (_e443 * _e426)) * -0.13333334f) * _e453));
    let _e463 = ((_e399 + (0.012f * _e411)) + (((_e426 - (_e443 * _e430)) * 0.041666668f) * _e453));
    let _e464 = function_3(_e460, _e463, 24.7f, 68f, _e403);
    let _e466 = (_e460 + (0.018f * _e464));
    let _e468 = (_e463 + (0.005f * _e464));
    let _e469 = function_3(_e466, _e468, 52.3f, 91f, _e403);
    let _e474 = function_3((_e466 + (0.009f * _e469)), (_e468 - (0.003f * param_20)), 46f, 218f, _e403);
    let _e478 = ((_e466 + (0.007f * _e474)) + (0.006f * _e469));
    let _e480 = (1.42f - (_e403 * 84f));
    if (_e480 != _e480) {
        phi_25572_ = true;
    } else {
        phi_25572_ = (0f >= _e480);
    }
    let _e484 = phi_25572_;
    let _e485 = select(_e480, 0f, _e484);
    if (_e485 != _e485) {
        phi_25587_ = true;
    } else {
        phi_25587_ = (1f <= _e485);
    }
    let _e489 = phi_25587_;
    let _e490 = select(_e485, 1f, _e489);
    let _e494 = ((_e490 * _e490) * (3f - (2f * _e490)));
    if (_e494 <= 0f) {
        phi_25557_ = 0f;
    } else {
        let _e501 = function_1(((_e478 * 48f) + 83f), ((_e468 - floor(_e468)) * 117f), 117f);
        let _e502 = (_e501 - 0.56f);
        phi_25557_ = (_e494 * ((1f / (1f + (((38f + (116f * _e494)) * _e502) * _e502))) - 0.36f));
    }
    let _e512 = phi_25557_;
    let _e513 = function_3(_e478, _e468, 106f, 163f, _e403);
    let _e516 = ((0.68f * _e512) + (0.73f * _e513));
    if (param_22 > 0.5f) {
        let _e520 = function_3((_e478 + (0.004f * _e513)), _e468, 192f, 279f, _e403);
        phi_1636_ = (_e516 + (0.59f * _e520));
    } else {
        phi_1636_ = _e516;
    }
    let _e524 = phi_1636_;
    if (param_22 > 1.5f) {
        let _e528 = function_3(_e478, (_e468 + (0.002f * _e474)), 378f, 421f, _e403);
        phi_1646_ = (_e524 + (0.4f * _e528));
    } else {
        phi_1646_ = _e524;
    }
    let _e532 = phi_1646_;
    return ((((((0.74f * _e404) + (0.69f * _e411)) + (0.68f * _e464)) + (0.78f * _e469)) + (0.67f * _e474)) + ((1f + (0.65f * _e474)) * _e532));
}

fn function_5() {
    var phi_12410_: bool;
    var phi_12429_: bool;
    var phi_12444_: bool;
    var phi_535_: f32;
    var phi_536_: f32;
    var phi_537_: f32;
    var phi_538_: bool;
    var phi_539_: f32;
    var phi_540_: bool;
    var phi_545_: f32;
    var phi_562_: bool;
    var phi_568_: f32;
    var phi_574_: f32;
    var phi_636_: i32;
    var phi_744_: vec3<f32>;
    var phi_746_: vec3<f32>;
    var phi_747_: bool;
    var phi_13326_: bool;
    var phi_13341_: bool;
    var phi_13360_: bool;
    var phi_13375_: bool;
    var phi_908_: f32;
    var phi_926_: f32;
    var phi_13408_: bool;
    var phi_13423_: bool;
    var phi_12500_: f32;
    var phi_971_: vec3<f32>;
    var phi_972_: vec3<f32>;
    var phi_973_: vec3<f32>;
    var phi_14297_: bool;
    var phi_14312_: bool;
    var phi_14331_: bool;
    var phi_14346_: bool;
    var phi_1105_: f32;
    var phi_1123_: f32;
    var phi_14379_: bool;
    var phi_14394_: bool;
    var phi_13471_: f32;
    var phi_1168_: vec3<f32>;
    var phi_1180_: vec3<f32>;
    var phi_1181_: vec3<f32>;
    var phi_1182_: vec3<f32>;
    var phi_14415_: bool;
    var phi_14434_: bool;
    var phi_14449_: bool;
    var phi_1234_: f32;
    var phi_1235_: f32;
    var phi_1236_: f32;
    var phi_1237_: bool;
    var phi_1238_: f32;
    var phi_1239_: bool;
    var phi_1244_: f32;
    var phi_14638_: bool;
    var phi_14653_: bool;
    var phi_14698_: bool;
    var phi_14713_: bool;
    var phi_14683_: f32;
    var phi_14762_: bool;
    var phi_14777_: bool;
    var phi_14747_: f32;
    var phi_14826_: bool;
    var phi_14841_: bool;
    var phi_14811_: f32;
    var phi_14890_: bool;
    var phi_14905_: bool;
    var phi_14875_: f32;
    var phi_14954_: bool;
    var phi_14969_: bool;
    var phi_14939_: f32;
    var phi_15018_: bool;
    var phi_15033_: bool;
    var phi_15003_: f32;
    var phi_14623_: vec3<f32>;
    var phi_15185_: bool;
    var phi_15200_: bool;
    var phi_15225_: bool;
    var phi_15240_: bool;
    var phi_15265_: bool;
    var phi_15280_: bool;
    var phi_15157_: vec3<f32>;
    var phi_15159_: vec3<f32>;
    var phi_15160_: bool;
    var phi_15165_: vec3<f32>;
    var phi_15166_: bool;
    var phi_15428_: bool;
    var phi_15443_: bool;
    var phi_15468_: bool;
    var phi_15483_: bool;
    var phi_15508_: bool;
    var phi_15523_: bool;
    var phi_15400_: vec3<f32>;
    var phi_15402_: vec3<f32>;
    var phi_15403_: bool;
    var phi_15408_: vec3<f32>;
    var phi_15409_: bool;
    var phi_15671_: bool;
    var phi_15686_: bool;
    var phi_15711_: bool;
    var phi_15726_: bool;
    var phi_15751_: bool;
    var phi_15766_: bool;
    var phi_15643_: vec3<f32>;
    var phi_15645_: vec3<f32>;
    var phi_15646_: bool;
    var phi_15651_: vec3<f32>;
    var phi_15652_: bool;
    var phi_1272_: vec3<f32>;
    var phi_1288_: vec3<f32>;
    var phi_1289_: vec3<f32>;
    var phi_1347_: vec4<f32>;
    var phi_1349_: vec4<f32>;
    var phi_1350_: bool;
    var phi_1371_: vec4<f32>;

    let _e391 = global;
    let _e411 = global_1.member.member_4[2u];
    let _e416 = global_1.member.member_4[3u];
    let _e422 = global_1.member.member[0u];
    let _e427 = global_1.member.member[1u];
    let _e430 = (((2f * (_e391.x + _e411)) - _e422) / _e427);
    let _e431 = ((_e427 - (2f * (_e391.y + _e416))) / _e427);
    let _e432 = vec2<i32>(select(0i, select(select(i32(_e391.x), i32(-2147483648), (_e391.x < -2147483600f)), 2147483647i, (_e391.x > 2147483500f)), (_e391.x == _e391.x)), select(0i, select(select(i32(_e391.y), i32(-2147483648), (_e391.y < -2147483600f)), 2147483647i, (_e391.y > 2147483500f)), (_e391.y == _e391.y)));
    let _e433 = textureLoad(global_2, _e432, 0u);
    let _e434 = textureLoad(global_3, _e432, 0u);
    let _e436 = (_e434.w == 0f);
    if _e436 {
        let _e440 = global_1.member.member_3[3u];
        if (_e440 > 2.5f) {
            phi_545_ = (1f - _e433.w);
        } else {
            if (_e433.x <= 0f) {
                phi_539_ = f32();
                phi_540_ = true;
            } else {
                if (_e440 < 0.5f) {
                    phi_537_ = f32();
                    phi_538_ = true;
                } else {
                    let _e445 = (_e440 > 1.5f);
                    if _e445 {
                        phi_536_ = f32();
                    } else {
                        let _e449 = global_1.member.member_4[0u];
                        if (_e449 > 0.5f) {
                            phi_535_ = 0f;
                        } else {
                            let _e454 = global_1.member.member_3[0u];
                            let _e455 = (15f + _e454);
                            if (_e455 != _e455) {
                                phi_12410_ = true;
                            } else {
                                phi_12410_ = (18f >= _e455);
                            }
                            let _e459 = phi_12410_;
                            let _e460 = select(_e455, 18f, _e459);
                            let _e463 = ((_e433.x - _e460) / (42f - _e460));
                            if (_e463 != _e463) {
                                phi_12429_ = true;
                            } else {
                                phi_12429_ = (0f >= _e463);
                            }
                            let _e467 = phi_12429_;
                            let _e468 = select(_e463, 0f, _e467);
                            if (_e468 != _e468) {
                                phi_12444_ = true;
                            } else {
                                phi_12444_ = (1f <= _e468);
                            }
                            let _e472 = phi_12444_;
                            let _e473 = select(_e468, 1f, _e472);
                            phi_535_ = ((_e473 * _e473) * (3f - (2f * _e473)));
                        }
                        let _e479 = phi_535_;
                        phi_536_ = _e479;
                    }
                    let _e481 = phi_536_;
                    phi_537_ = _e481;
                    phi_538_ = _e445;
                }
                let _e483 = phi_537_;
                let _e485 = phi_538_;
                phi_539_ = _e483;
                phi_540_ = _e485;
            }
            let _e487 = phi_539_;
            let _e489 = phi_540_;
            phi_545_ = select(_e487, 1f, _e489);
        }
        let _e494 = phi_545_;
        let _e495 = (_e494 > 0f);
        if _e495 {
            if (_e434.x == 0f) {
                phi_562_ = (_e434.y != 0f);
            } else {
                phi_562_ = true;
            }
            let _e503 = phi_562_;
            if _e503 {
                phi_568_ = (atan2(_e434.y, _e434.x) * 0.15915494f);
            } else {
                phi_568_ = 0f;
            }
            let _e507 = phi_568_;
            if (_e507 < 0f) {
                phi_574_ = (_e507 + 1f);
            } else {
                phi_574_ = _e507;
            }
            let _e511 = phi_574_;
            let _e513 = select(_e434.z, -1f, (_e434.z < -1f));
            let _e519 = ((_e511 * 2048f) - 0.5f);
            let _e520 = ((acos(select(_e513, 1f, (_e513 > 1f))) * 325.9493f) - 0.5f);
            let _e521 = floor(_e519);
            let _e522 = floor(_e520);
            let _e529 = select(0i, select(select(i32(_e521), i32(-2147483648), (_e521 < -2147483600f)), 2147483647i, (_e521 > 2147483500f)), (_e521 == _e521));
            let _e536 = select(0i, select(select(i32(_e522), i32(-2147483648), (_e522 < -2147483600f)), 2147483647i, (_e522 > 2147483500f)), (_e522 == _e522));
            let _e538 = select(_e529, 2047i, (_e529 < 0i));
            let _e540 = select(0i, _e536, (0i < _e536));
            if (_e529 == 2047i) {
                phi_636_ = 0i;
            } else {
                phi_636_ = (_e529 + 1i);
            }
            let _e544 = phi_636_;
            let _e545 = (_e536 + 1i);
            let _e547 = select(_e545, 1023i, (1023i < _e545));
            let _e548 = (_e519 - _e521);
            let _e549 = (_e520 - _e522);
            let _e551 = textureLoad(global_4, vec2<i32>(_e538, _e540), 0u);
            let _e553 = textureLoad(global_4, vec2<i32>(_e544, _e540), 0u);
            let _e555 = textureLoad(global_4, vec2<i32>(_e538, _e547), 0u);
            let _e557 = textureLoad(global_4, vec2<i32>(_e544, _e547), 0u);
            let _e564 = exp2(((_e551.w * 255f) - 32f));
            let _e574 = exp2(((_e553.w * 255f) - 32f));
            let _e578 = (1f - _e548);
            let _e594 = exp2(((_e555.w * 255f) - 32f));
            let _e604 = exp2(((_e557.w * 255f) - 32f));
            let _e617 = (1f - _e549);
            phi_744_ = vec3<f32>((((((_e551.x * _e564) * _e578) + ((_e553.x * _e574) * _e548)) * _e617) + ((((_e555.x * _e594) * _e578) + ((_e557.x * _e604) * _e548)) * _e549)), (((((_e551.y * _e564) * _e578) + ((_e553.y * _e574) * _e548)) * _e617) + ((((_e555.y * _e594) * _e578) + ((_e557.y * _e604) * _e548)) * _e549)), (((((_e551.z * _e564) * _e578) + ((_e553.z * _e574) * _e548)) * _e617) + ((((_e555.z * _e594) * _e578) + ((_e557.z * _e604) * _e548)) * _e549)));
        } else {
            phi_744_ = vec3<f32>();
        }
        let _e629 = phi_744_;
        phi_746_ = _e629;
        phi_747_ = !(_e495);
    } else {
        phi_746_ = vec3<f32>();
        phi_747_ = true;
    }
    let _e632 = phi_746_;
    let _e634 = phi_747_;
    let _e636 = select(_e632, vec3<f32>(0f, 0f, 0f), vec3(_e634));
    let _e640 = global_1.member.member[2u];
    let _e650 = (((2f * _e640) / _e427) / sqrt((1f + ((_e640 * _e640) * ((_e430 * _e430) + (_e431 * _e431))))));
    let _e654 = global_1.member.member_3[3u];
    let _e655 = (_e654 > 2.5f);
    if _e655 {
        phi_1182_ = vec3<f32>(_e433.x, _e433.y, _e433.z);
    } else {
        if (_e654 > 0.5f) {
            if (_e433.x > 0f) {
                let _e662 = global_1.member.member_4[0u];
                if (_e662 > 0.5f) {
                    let _e856 = global_1.member.member_3[0u];
                    let _e860 = global_1.member.member_1[0u];
                    if (_e433.x <= _e856) {
                        phi_12500_ = 0f;
                    } else {
                        let _e862 = sqrt(_e856);
                        let _e863 = (_e856 - 1f);
                        let _e867 = ((_e863 / (_e862 + 1f)) + (1f - _e860));
                        let _e870 = (((3f * _e867) * _e867) / _e862);
                        let _e871 = (3f * _e863);
                        let _e875 = ((_e433.x - _e856) / (sqrt(_e433.x) + _e862));
                        let _e879 = (_e875 * 0.092648365f);
                        let _e880 = (4f * _e870);
                        let _e881 = (_e863 * 6f);
                        let _e882 = (4f * _e862);
                        let _e890 = (3f * _e862);
                        let _e898 = (_e875 * 0.16412218f);
                        let _e915 = (_e875 * 0.046344984f);
                        let _e930 = (_e875 * 0.2631304f);
                        let _e948 = (_e875 * 0.01990066f);
                        let _e963 = (_e875 * 0.38743395f);
                        let _e981 = (_e875 * 0.0069746496f);
                        let _e996 = (_e875 * 0.52935356f);
                        let _e1014 = (_e875 * 0.0018291775f);
                        let _e1029 = (_e875 * 0.67614776f);
                        let _e1047 = (_e875 * 0.00030325298f);
                        let _e1062 = (_e875 * 0.8116848f);
                        let _e1080 = (_e875 * 0.000021282705f);
                        let _e1095 = (_e875 * 0.9191453f);
                        let _e1113 = (_e875 * 0.0000001488381f);
                        let _e1128 = (_e875 * 0.9841854f);
                        phi_12500_ = (((((17.651384f * _e856) * _e856) * _e856) * (((1.5f * _e875) * _e875) * ((((((((0.1894506f * (((0.018969808f * (_e880 + (_e879 * (_e881 + (_e879 * (_e882 + _e879)))))) / ((_e862 + _e879) * (_e870 + (_e879 * (_e871 + (_e879 * (_e890 + _e879))))))) + ((0.049197774f * (_e880 + (_e898 * (_e881 + (_e898 * (_e882 + _e898)))))) / ((_e862 + _e898) * (_e870 + (_e898 * (_e871 + (_e898 * (_e890 + _e898))))))))) + (0.1826034f * (((0.005979588f * (_e880 + (_e915 * (_e881 + (_e915 * (_e882 + _e915)))))) / ((_e862 + _e915) * (_e870 + (_e915 * (_e871 + (_e915 * (_e890 + _e915))))))) + ((0.10804841f * (_e880 + (_e930 * (_e881 + (_e930 * (_e882 + _e930)))))) / ((_e862 + _e930) * (_e870 + (_e930 * (_e871 + (_e930 * (_e890 + _e930)))))))))) + (0.1691565f * (((0.0014614337f * (_e880 + (_e948 * (_e881 + (_e948 * (_e882 + _e948)))))) / ((_e862 + _e948) * (_e870 + (_e948 * (_e871 + (_e948 * (_e890 + _e948))))))) + ((0.20590305f * (_e880 + (_e963 * (_e881 + (_e963 * (_e882 + _e963)))))) / ((_e862 + _e963) * (_e870 + (_e963 * (_e871 + (_e963 * (_e890 + _e963)))))))))) + (0.149596f * (((0.00025460718f * (_e880 + (_e981 * (_e881 + (_e981 * (_e882 + _e981)))))) / ((_e862 + _e981) * (_e870 + (_e981 * (_e871 + (_e981 * (_e890 + _e981))))))) + ((0.3463988f * (_e880 + (_e996 * (_e881 + (_e996 * (_e882 + _e996)))))) / ((_e862 + _e996) * (_e870 + (_e996 * (_e871 + (_e996 * (_e890 + _e996)))))))))) + (0.124629f * (((0.00002735855f * (_e880 + (_e1014 * (_e881 + (_e1014 * (_e882 + _e1014)))))) / ((_e862 + _e1014) * (_e870 + (_e1014 * (_e871 + (_e1014 * (_e890 + _e1014))))))) + ((0.520878f * (_e880 + (_e1029 * (_e881 + (_e1029 * (_e882 + _e1029)))))) / ((_e862 + _e1029) * (_e870 + (_e1029 * (_e871 + (_e1029 * (_e890 + _e1029)))))))))) + (0.09515851f * (((0.0000013688057f * (_e880 + (_e1047 * (_e881 + (_e1047 * (_e882 + _e1047)))))) / ((_e862 + _e1047) * (_e870 + (_e1047 * (_e871 + (_e1047 * (_e890 + _e1047))))))) + ((0.70628345f * (_e880 + (_e1062 * (_e881 + (_e1062 * (_e882 + _e1062)))))) / ((_e862 + _e1062) * (_e870 + (_e1062 * (_e871 + (_e1062 * (_e890 + _e1062)))))))))) + (0.06225352f * (((0.000000016344742f * (_e880 + (_e1080 * (_e881 + (_e1080 * (_e882 + _e1080)))))) / ((_e862 + _e1080) * (_e870 + (_e1080 * (_e871 + (_e1080 * (_e890 + _e1080))))))) + ((0.86890763f * (_e880 + (_e1095 * (_e881 + (_e1095 * (_e882 + _e1095)))))) / ((_e862 + _e1095) * (_e870 + (_e1095 * (_e871 + (_e1095 * (_e890 + _e1095)))))))))) + (0.02715246f * (((0.000000000004180134f * (_e880 + (_e1113 * (_e881 + (_e1113 * (_e882 + _e1113)))))) / ((_e862 + _e1113) * (_e870 + (_e1113 * (_e871 + (_e1113 * (_e890 + _e1113))))))) + ((0.9737815f * (_e880 + (_e1128 * (_e881 + (_e1128 * (_e882 + _e1128)))))) / ((_e862 + _e1128) * (_e870 + (_e1128 * (_e871 + (_e1128 * (_e890 + _e1128)))))))))))) / ((_e433.x * _e433.x) * (_e870 + (_e875 * (_e871 + (_e875 * (_e890 + _e875)))))));
                    }
                    let _e1159 = phi_12500_;
                    let _e1161 = (_e433.z * _e433.z);
                    phi_971_ = vec3(((_e1159 * _e1161) * _e1161));
                } else {
                    let _e667 = global_1.member.member_3[0u];
                    let _e668 = (_e667 / _e433.x);
                    let _e673 = (1f - sqrt(_e668));
                    if (_e673 != _e673) {
                        phi_13326_ = true;
                    } else {
                        phi_13326_ = (0f >= _e673);
                    }
                    let _e677 = phi_13326_;
                    let _e683 = global_1.member.member_1[1u];
                    let _e687 = global_1.member.member_1[2u];
                    let _e694 = global_1.member.member_1[3u];
                    let _e697 = ((_e683 * sin(_e687)) * cos((_e433.y - _e694)));
                    let _e699 = (_e683 * cos(_e687));
                    let _e704 = ((_e683 * _e683) + (_e433.x * (_e433.x - (2f * _e697))));
                    if (_e704 != _e704) {
                        phi_13341_ = true;
                    } else {
                        phi_13341_ = (0.0001f >= _e704);
                    }
                    let _e708 = phi_13341_;
                    let _e709 = select(_e704, 0.0001f, _e708);
                    let _e710 = (_e433.x - _e697);
                    let _e720 = ((_e650 * sqrt((_e709 * (1f + ((_e710 * _e710) / ((_e699 * _e699) + (0.095f * _e709))))))) / _e433.x);
                    let _e726 = global_1.member.member_1[0u];
                    let _e728 = (7.5f * ((_e667 * sqrt(_e667)) + _e726));
                    let _e732 = global_1.member.member[3u];
                    let _e735 = ((_e732 - _e433.w) / _e728);
                    let _e736 = floor(_e735);
                    let _e737 = (_e735 - _e736);
                    let _e739 = ((2f * _e737) - 0.5f);
                    if (_e739 != _e739) {
                        phi_13360_ = true;
                    } else {
                        phi_13360_ = (0f >= _e739);
                    }
                    let _e743 = phi_13360_;
                    let _e744 = select(_e739, 0f, _e743);
                    if (_e744 != _e744) {
                        phi_13375_ = true;
                    } else {
                        phi_13375_ = (1f <= _e744);
                    }
                    let _e748 = phi_13375_;
                    let _e749 = select(_e744, 1f, _e748);
                    let _e753 = ((_e749 * _e749) * (3f - (2f * _e749)));
                    let _e757 = (_e728 / ((_e433.x * sqrt(_e433.x)) + _e726));
                    let _e759 = log((_e433.x / _e667));
                    let _e764 = ((_e433.y - (6.2831855f * floor((_e433.y * 0.15915494f)))) * 0.15915494f);
                    if (_e753 < 1f) {
                        let _e766 = (_e736 * 0.618034f);
                        let _e776 = global_1.member.member_4[1u];
                        let _e777 = function_4((_e759 + (2.7f * (_e766 - floor(_e766)))), _e764, (_e737 * _e757), _e720, _e776);
                        phi_908_ = ((1f - _e753) * _e777);
                    } else {
                        phi_908_ = 0f;
                    }
                    let _e780 = phi_908_;
                    if (_e753 > 0f) {
                        let _e783 = ((_e736 + 1f) * 0.618034f);
                        let _e793 = global_1.member.member_4[1u];
                        let _e794 = function_4((_e759 + (2.7f * (_e783 - floor(_e783)))), _e764, ((_e737 - 1f) * _e757), _e720, _e793);
                        phi_926_ = (_e780 + (_e753 * _e794));
                    } else {
                        phi_926_ = _e780;
                    }
                    let _e798 = phi_926_;
                    let _e804 = (_e798 / sqrt((1f - ((2f * _e753) * (1f - _e753)))));
                    let _e807 = (_e433.x / (5.5f + (1.16f * _e667)));
                    let _e808 = (_e807 * _e807);
                    let _e809 = (_e808 * _e808);
                    let _e817 = global_1.member.member_3[1u];
                    let _e820 = (5f * (1f - (_e433.x / _e817)));
                    if (_e820 != _e820) {
                        phi_13408_ = true;
                    } else {
                        phi_13408_ = (0f >= _e820);
                    }
                    let _e824 = phi_13408_;
                    let _e825 = select(_e820, 0f, _e824);
                    if (_e825 != _e825) {
                        phi_13423_ = true;
                    } else {
                        phi_13423_ = (1f <= _e825);
                    }
                    let _e829 = phi_13423_;
                    let _e830 = select(_e825, 1f, _e829);
                    let _e844 = exp2((2.85f * _e804));
                    let _e850 = function_2(((_e433.z * sqrt(sqrt(((((17.651384f * _e668) * _e668) * _e668) * select(_e673, 0f, _e677))))) * (1.02f + (0.09f * _e804))));
                    phi_971_ = (_e850 * ((0.36f + ((1.51f * _e844) / (1f + (0.095f * _e844)))) * ((0.035f + (0.965f / (1f + (_e809 * _e809)))) * ((_e830 * _e830) * (3f - (2f * _e830))))));
                }
                let _e1166 = phi_971_;
                phi_972_ = _e1166;
            } else {
                phi_972_ = vec3<f32>(0f, 0f, 0f);
            }
            let _e1168 = phi_972_;
            phi_973_ = _e1168;
        } else {
            phi_973_ = vec3<f32>(0f, 0f, 0f);
        }
        let _e1170 = phi_973_;
        if (_e434.w > 0f) {
            if (_e654 > 1.5f) {
                let _e1177 = global_1.member.member_4[0u];
                if (_e1177 > 0.5f) {
                    let _e1370 = global_1.member.member_3[0u];
                    let _e1374 = global_1.member.member_1[0u];
                    if (_e434.x <= _e1370) {
                        phi_13471_ = 0f;
                    } else {
                        let _e1376 = sqrt(_e1370);
                        let _e1377 = (_e1370 - 1f);
                        let _e1381 = ((_e1377 / (_e1376 + 1f)) + (1f - _e1374));
                        let _e1384 = (((3f * _e1381) * _e1381) / _e1376);
                        let _e1385 = (3f * _e1377);
                        let _e1389 = ((_e434.x - _e1370) / (sqrt(_e434.x) + _e1376));
                        let _e1393 = (_e1389 * 0.092648365f);
                        let _e1394 = (4f * _e1384);
                        let _e1395 = (_e1377 * 6f);
                        let _e1396 = (4f * _e1376);
                        let _e1404 = (3f * _e1376);
                        let _e1412 = (_e1389 * 0.16412218f);
                        let _e1429 = (_e1389 * 0.046344984f);
                        let _e1444 = (_e1389 * 0.2631304f);
                        let _e1462 = (_e1389 * 0.01990066f);
                        let _e1477 = (_e1389 * 0.38743395f);
                        let _e1495 = (_e1389 * 0.0069746496f);
                        let _e1510 = (_e1389 * 0.52935356f);
                        let _e1528 = (_e1389 * 0.0018291775f);
                        let _e1543 = (_e1389 * 0.67614776f);
                        let _e1561 = (_e1389 * 0.00030325298f);
                        let _e1576 = (_e1389 * 0.8116848f);
                        let _e1594 = (_e1389 * 0.000021282705f);
                        let _e1609 = (_e1389 * 0.9191453f);
                        let _e1627 = (_e1389 * 0.0000001488381f);
                        let _e1642 = (_e1389 * 0.9841854f);
                        phi_13471_ = (((((17.651384f * _e1370) * _e1370) * _e1370) * (((1.5f * _e1389) * _e1389) * ((((((((0.1894506f * (((0.018969808f * (_e1394 + (_e1393 * (_e1395 + (_e1393 * (_e1396 + _e1393)))))) / ((_e1376 + _e1393) * (_e1384 + (_e1393 * (_e1385 + (_e1393 * (_e1404 + _e1393))))))) + ((0.049197774f * (_e1394 + (_e1412 * (_e1395 + (_e1412 * (_e1396 + _e1412)))))) / ((_e1376 + _e1412) * (_e1384 + (_e1412 * (_e1385 + (_e1412 * (_e1404 + _e1412))))))))) + (0.1826034f * (((0.005979588f * (_e1394 + (_e1429 * (_e1395 + (_e1429 * (_e1396 + _e1429)))))) / ((_e1376 + _e1429) * (_e1384 + (_e1429 * (_e1385 + (_e1429 * (_e1404 + _e1429))))))) + ((0.10804841f * (_e1394 + (_e1444 * (_e1395 + (_e1444 * (_e1396 + _e1444)))))) / ((_e1376 + _e1444) * (_e1384 + (_e1444 * (_e1385 + (_e1444 * (_e1404 + _e1444)))))))))) + (0.1691565f * (((0.0014614337f * (_e1394 + (_e1462 * (_e1395 + (_e1462 * (_e1396 + _e1462)))))) / ((_e1376 + _e1462) * (_e1384 + (_e1462 * (_e1385 + (_e1462 * (_e1404 + _e1462))))))) + ((0.20590305f * (_e1394 + (_e1477 * (_e1395 + (_e1477 * (_e1396 + _e1477)))))) / ((_e1376 + _e1477) * (_e1384 + (_e1477 * (_e1385 + (_e1477 * (_e1404 + _e1477)))))))))) + (0.149596f * (((0.00025460718f * (_e1394 + (_e1495 * (_e1395 + (_e1495 * (_e1396 + _e1495)))))) / ((_e1376 + _e1495) * (_e1384 + (_e1495 * (_e1385 + (_e1495 * (_e1404 + _e1495))))))) + ((0.3463988f * (_e1394 + (_e1510 * (_e1395 + (_e1510 * (_e1396 + _e1510)))))) / ((_e1376 + _e1510) * (_e1384 + (_e1510 * (_e1385 + (_e1510 * (_e1404 + _e1510)))))))))) + (0.124629f * (((0.00002735855f * (_e1394 + (_e1528 * (_e1395 + (_e1528 * (_e1396 + _e1528)))))) / ((_e1376 + _e1528) * (_e1384 + (_e1528 * (_e1385 + (_e1528 * (_e1404 + _e1528))))))) + ((0.520878f * (_e1394 + (_e1543 * (_e1395 + (_e1543 * (_e1396 + _e1543)))))) / ((_e1376 + _e1543) * (_e1384 + (_e1543 * (_e1385 + (_e1543 * (_e1404 + _e1543)))))))))) + (0.09515851f * (((0.0000013688057f * (_e1394 + (_e1561 * (_e1395 + (_e1561 * (_e1396 + _e1561)))))) / ((_e1376 + _e1561) * (_e1384 + (_e1561 * (_e1385 + (_e1561 * (_e1404 + _e1561))))))) + ((0.70628345f * (_e1394 + (_e1576 * (_e1395 + (_e1576 * (_e1396 + _e1576)))))) / ((_e1376 + _e1576) * (_e1384 + (_e1576 * (_e1385 + (_e1576 * (_e1404 + _e1576)))))))))) + (0.06225352f * (((0.000000016344742f * (_e1394 + (_e1594 * (_e1395 + (_e1594 * (_e1396 + _e1594)))))) / ((_e1376 + _e1594) * (_e1384 + (_e1594 * (_e1385 + (_e1594 * (_e1404 + _e1594))))))) + ((0.86890763f * (_e1394 + (_e1609 * (_e1395 + (_e1609 * (_e1396 + _e1609)))))) / ((_e1376 + _e1609) * (_e1384 + (_e1609 * (_e1385 + (_e1609 * (_e1404 + _e1609)))))))))) + (0.02715246f * (((0.000000000004180134f * (_e1394 + (_e1627 * (_e1395 + (_e1627 * (_e1396 + _e1627)))))) / ((_e1376 + _e1627) * (_e1384 + (_e1627 * (_e1385 + (_e1627 * (_e1404 + _e1627))))))) + ((0.9737815f * (_e1394 + (_e1642 * (_e1395 + (_e1642 * (_e1396 + _e1642)))))) / ((_e1376 + _e1642) * (_e1384 + (_e1642 * (_e1385 + (_e1642 * (_e1404 + _e1642)))))))))))) / ((_e434.x * _e434.x) * (_e1384 + (_e1389 * (_e1385 + (_e1389 * (_e1404 + _e1389)))))));
                    }
                    let _e1673 = phi_13471_;
                    let _e1675 = (_e434.z * _e434.z);
                    phi_1168_ = vec3(((_e1673 * _e1675) * _e1675));
                } else {
                    let _e1182 = global_1.member.member_3[0u];
                    let _e1183 = (_e1182 / _e434.x);
                    let _e1188 = (1f - sqrt(_e1183));
                    if (_e1188 != _e1188) {
                        phi_14297_ = true;
                    } else {
                        phi_14297_ = (0f >= _e1188);
                    }
                    let _e1192 = phi_14297_;
                    let _e1198 = global_1.member.member_1[1u];
                    let _e1202 = global_1.member.member_1[2u];
                    let _e1209 = global_1.member.member_1[3u];
                    let _e1212 = ((_e1198 * sin(_e1202)) * cos((_e434.y - _e1209)));
                    let _e1214 = (_e1198 * cos(_e1202));
                    let _e1219 = ((_e1198 * _e1198) + (_e434.x * (_e434.x - (2f * _e1212))));
                    if (_e1219 != _e1219) {
                        phi_14312_ = true;
                    } else {
                        phi_14312_ = (0.0001f >= _e1219);
                    }
                    let _e1223 = phi_14312_;
                    let _e1224 = select(_e1219, 0.0001f, _e1223);
                    let _e1225 = (_e434.x - _e1212);
                    let _e1235 = ((_e650 * sqrt((_e1224 * (1f + ((_e1225 * _e1225) / ((_e1214 * _e1214) + (0.095f * _e1224))))))) / _e434.x);
                    let _e1241 = global_1.member.member_1[0u];
                    let _e1243 = (7.5f * ((_e1182 * sqrt(_e1182)) + _e1241));
                    let _e1247 = global_1.member.member[3u];
                    let _e1249 = ((_e1247 - _e434.w) / _e1243);
                    let _e1250 = floor(_e1249);
                    let _e1251 = (_e1249 - _e1250);
                    let _e1253 = ((2f * _e1251) - 0.5f);
                    if (_e1253 != _e1253) {
                        phi_14331_ = true;
                    } else {
                        phi_14331_ = (0f >= _e1253);
                    }
                    let _e1257 = phi_14331_;
                    let _e1258 = select(_e1253, 0f, _e1257);
                    if (_e1258 != _e1258) {
                        phi_14346_ = true;
                    } else {
                        phi_14346_ = (1f <= _e1258);
                    }
                    let _e1262 = phi_14346_;
                    let _e1263 = select(_e1258, 1f, _e1262);
                    let _e1267 = ((_e1263 * _e1263) * (3f - (2f * _e1263)));
                    let _e1271 = (_e1243 / ((_e434.x * sqrt(_e434.x)) + _e1241));
                    let _e1273 = log((_e434.x / _e1182));
                    let _e1278 = ((_e434.y - (6.2831855f * floor((_e434.y * 0.15915494f)))) * 0.15915494f);
                    if (_e1267 < 1f) {
                        let _e1280 = (_e1250 * 0.618034f);
                        let _e1290 = global_1.member.member_4[1u];
                        let _e1291 = function_4((_e1273 + (2.7f * (_e1280 - floor(_e1280)))), _e1278, (_e1251 * _e1271), _e1235, _e1290);
                        phi_1105_ = ((1f - _e1267) * _e1291);
                    } else {
                        phi_1105_ = 0f;
                    }
                    let _e1294 = phi_1105_;
                    if (_e1267 > 0f) {
                        let _e1297 = ((_e1250 + 1f) * 0.618034f);
                        let _e1307 = global_1.member.member_4[1u];
                        let _e1308 = function_4((_e1273 + (2.7f * (_e1297 - floor(_e1297)))), _e1278, ((_e1251 - 1f) * _e1271), _e1235, _e1307);
                        phi_1123_ = (_e1294 + (_e1267 * _e1308));
                    } else {
                        phi_1123_ = _e1294;
                    }
                    let _e1312 = phi_1123_;
                    let _e1318 = (_e1312 / sqrt((1f - ((2f * _e1267) * (1f - _e1267)))));
                    let _e1321 = (_e434.x / (5.5f + (1.16f * _e1182)));
                    let _e1322 = (_e1321 * _e1321);
                    let _e1323 = (_e1322 * _e1322);
                    let _e1331 = global_1.member.member_3[1u];
                    let _e1334 = (5f * (1f - (_e434.x / _e1331)));
                    if (_e1334 != _e1334) {
                        phi_14379_ = true;
                    } else {
                        phi_14379_ = (0f >= _e1334);
                    }
                    let _e1338 = phi_14379_;
                    let _e1339 = select(_e1334, 0f, _e1338);
                    if (_e1339 != _e1339) {
                        phi_14394_ = true;
                    } else {
                        phi_14394_ = (1f <= _e1339);
                    }
                    let _e1343 = phi_14394_;
                    let _e1344 = select(_e1339, 1f, _e1343);
                    let _e1358 = exp2((2.85f * _e1318));
                    let _e1364 = function_2(((_e434.z * sqrt(sqrt(((((17.651384f * _e1183) * _e1183) * _e1183) * select(_e1188, 0f, _e1192))))) * (1.02f + (0.09f * _e1318))));
                    phi_1168_ = (_e1364 * ((0.36f + ((1.51f * _e1358) / (1f + (0.095f * _e1358)))) * ((0.035f + (0.965f / (1f + (_e1323 * _e1323)))) * ((_e1344 * _e1344) * (3f - (2f * _e1344))))));
                }
                let _e1680 = phi_1168_;
                phi_1180_ = (_e1170 + _e1680);
            } else {
                phi_1180_ = _e1170;
            }
            let _e1683 = phi_1180_;
            phi_1181_ = _e1683;
        } else {
            phi_1181_ = _e1170;
        }
        let _e1685 = phi_1181_;
        phi_1182_ = _e1685;
    }
    let _e1691 = phi_1182_;
    if _e436 {
        if _e655 {
            phi_1244_ = (1f - _e433.w);
        } else {
            if (_e433.x <= 0f) {
                phi_1238_ = f32();
                phi_1239_ = true;
            } else {
                if (_e654 < 0.5f) {
                    phi_1236_ = f32();
                    phi_1237_ = true;
                } else {
                    let _e1695 = (_e654 > 1.5f);
                    if _e1695 {
                        phi_1235_ = f32();
                    } else {
                        let _e1699 = global_1.member.member_4[0u];
                        if (_e1699 > 0.5f) {
                            phi_1234_ = 0f;
                        } else {
                            let _e1704 = global_1.member.member_3[0u];
                            let _e1705 = (15f + _e1704);
                            if (_e1705 != _e1705) {
                                phi_14415_ = true;
                            } else {
                                phi_14415_ = (18f >= _e1705);
                            }
                            let _e1709 = phi_14415_;
                            let _e1710 = select(_e1705, 18f, _e1709);
                            let _e1713 = ((_e433.x - _e1710) / (42f - _e1710));
                            if (_e1713 != _e1713) {
                                phi_14434_ = true;
                            } else {
                                phi_14434_ = (0f >= _e1713);
                            }
                            let _e1717 = phi_14434_;
                            let _e1718 = select(_e1713, 0f, _e1717);
                            if (_e1718 != _e1718) {
                                phi_14449_ = true;
                            } else {
                                phi_14449_ = (1f <= _e1718);
                            }
                            let _e1722 = phi_14449_;
                            let _e1723 = select(_e1718, 1f, _e1722);
                            phi_1234_ = ((_e1723 * _e1723) * (3f - (2f * _e1723)));
                        }
                        let _e1729 = phi_1234_;
                        phi_1235_ = _e1729;
                    }
                    let _e1731 = phi_1235_;
                    phi_1236_ = _e1731;
                    phi_1237_ = _e1695;
                }
                let _e1733 = phi_1236_;
                let _e1735 = phi_1237_;
                phi_1238_ = _e1733;
                phi_1239_ = _e1735;
            }
            let _e1737 = phi_1238_;
            let _e1739 = phi_1239_;
            phi_1244_ = select(_e1737, 1f, _e1739);
        }
        let _e1744 = phi_1244_;
        if (_e1744 > 0f) {
            let _e1749 = global_1.member.member_4[0u];
            if (_e1749 <= 0.5f) {
                let _e1758 = (((0.042f * _e434.x) + (0.247f * _e434.y)) + (0.968f * _e434.z));
                let _e1763 = (0.245f + (0.39f * exp2(((-68f * _e1758) * _e1758))));
                let _e1766 = ((0.38f - abs(_e1758)) * 9f);
                if (_e1766 != _e1766) {
                    phi_14638_ = true;
                } else {
                    phi_14638_ = (0f >= _e1766);
                }
                let _e1770 = phi_14638_;
                let _e1771 = select(_e1766, 0f, _e1770);
                if (_e1771 != _e1771) {
                    phi_14653_ = true;
                } else {
                    phi_14653_ = (1f <= _e1771);
                }
                let _e1775 = phi_14653_;
                let _e1776 = select(_e1771, 1f, _e1775);
                let _e1780 = ((_e1776 * _e1776) * (3f - (2f * _e1776)));
                if (_e1780 <= 0f) {
                    phi_14623_ = vec3<f32>(0f, 0f, 0f);
                } else {
                    let _e1791 = (atan2(((0.969f * _e434.y) - (0.247f * _e434.z)), (((0.9991f * _e434.x) - (0.0104f * _e434.y)) - (0.0407f * _e434.z))) * 0.15915494f);
                    let _e1793 = (_e1791 + (0.12f * _e1758));
                    let _e1795 = (1.32f - (_e650 * 16.5f));
                    if (_e1795 != _e1795) {
                        phi_14698_ = true;
                    } else {
                        phi_14698_ = (0f >= _e1795);
                    }
                    let _e1799 = phi_14698_;
                    let _e1800 = select(_e1795, 0f, _e1799);
                    if (_e1800 != _e1800) {
                        phi_14713_ = true;
                    } else {
                        phi_14713_ = (1f <= _e1800);
                    }
                    let _e1804 = phi_14713_;
                    let _e1805 = select(_e1800, 1f, _e1804);
                    let _e1809 = ((_e1805 * _e1805) * (3f - (2f * _e1805)));
                    if (_e1809 <= 0f) {
                        phi_14683_ = 0f;
                    } else {
                        let _e1816 = function_1(((_e1758 * 11f) + 13.690001f), ((_e1793 - floor(_e1793)) * 37f), 37f);
                        phi_14683_ = (_e1809 * (_e1816 - 0.5f));
                    }
                    let _e1820 = phi_14683_;
                    let _e1822 = (_e1758 + (0.084f * _e1820));
                    let _e1824 = (_e1791 - (0.16f * _e1822));
                    let _e1826 = (1.32f - (_e650 * 43.5f));
                    if (_e1826 != _e1826) {
                        phi_14762_ = true;
                    } else {
                        phi_14762_ = (0f >= _e1826);
                    }
                    let _e1830 = phi_14762_;
                    let _e1831 = select(_e1826, 0f, _e1830);
                    if (_e1831 != _e1831) {
                        phi_14777_ = true;
                    } else {
                        phi_14777_ = (1f <= _e1831);
                    }
                    let _e1835 = phi_14777_;
                    let _e1836 = select(_e1831, 1f, _e1835);
                    let _e1840 = ((_e1836 * _e1836) * (3f - (2f * _e1836)));
                    if (_e1840 <= 0f) {
                        phi_14747_ = 0f;
                    } else {
                        let _e1847 = function_1(((_e1822 * 29f) + 34.41f), ((_e1824 - floor(_e1824)) * 93f), 93f);
                        phi_14747_ = (_e1840 * (_e1847 - 0.5f));
                    }
                    let _e1851 = phi_14747_;
                    let _e1853 = (_e1822 + (0.032f * _e1851));
                    let _e1855 = (_e1791 + (0.007f * _e1851));
                    let _e1857 = (_e1855 + (0.1f * _e1822));
                    let _e1859 = (1.32f - (_e650 * 114f));
                    if (_e1859 != _e1859) {
                        phi_14826_ = true;
                    } else {
                        phi_14826_ = (0f >= _e1859);
                    }
                    let _e1863 = phi_14826_;
                    let _e1864 = select(_e1859, 0f, _e1863);
                    if (_e1864 != _e1864) {
                        phi_14841_ = true;
                    } else {
                        phi_14841_ = (1f <= _e1864);
                    }
                    let _e1868 = phi_14841_;
                    let _e1869 = select(_e1864, 1f, _e1868);
                    let _e1873 = ((_e1869 * _e1869) * (3f - (2f * _e1869)));
                    if (_e1873 <= 0f) {
                        phi_14811_ = 0f;
                    } else {
                        let _e1880 = function_1(((_e1853 * 76f) + 66.23f), ((_e1857 - floor(_e1857)) * 179f), 179f);
                        phi_14811_ = (_e1873 * (_e1880 - 0.5f));
                    }
                    let _e1884 = phi_14811_;
                    let _e1886 = (_e1853 + (0.012f * _e1884));
                    let _e1888 = (_e1855 - (0.18f * _e1853));
                    let _e1890 = (1.32f - (_e650 * 258f));
                    if (_e1890 != _e1890) {
                        phi_14890_ = true;
                    } else {
                        phi_14890_ = (0f >= _e1890);
                    }
                    let _e1894 = phi_14890_;
                    let _e1895 = select(_e1890, 0f, _e1894);
                    if (_e1895 != _e1895) {
                        phi_14905_ = true;
                    } else {
                        phi_14905_ = (1f <= _e1895);
                    }
                    let _e1899 = phi_14905_;
                    let _e1900 = select(_e1895, 1f, _e1899);
                    let _e1904 = ((_e1900 * _e1900) * (3f - (2f * _e1900)));
                    if (_e1904 <= 0f) {
                        phi_14875_ = 0f;
                    } else {
                        let _e1911 = function_1(((_e1886 * 172f) + 159.47f), ((_e1888 - floor(_e1888)) * 431f), 431f);
                        phi_14875_ = (_e1904 * (_e1911 - 0.5f));
                    }
                    let _e1915 = phi_14875_;
                    let _e1919 = (1.32f - (_e650 * 571.5f));
                    if (_e1919 != _e1919) {
                        phi_14954_ = true;
                    } else {
                        phi_14954_ = (0f >= _e1919);
                    }
                    let _e1923 = phi_14954_;
                    let _e1924 = select(_e1919, 0f, _e1923);
                    if (_e1924 != _e1924) {
                        phi_14969_ = true;
                    } else {
                        phi_14969_ = (1f <= _e1924);
                    }
                    let _e1928 = phi_14969_;
                    let _e1929 = select(_e1924, 1f, _e1928);
                    let _e1933 = ((_e1929 * _e1929) * (3f - (2f * _e1929)));
                    if (_e1933 <= 0f) {
                        phi_14939_ = 0f;
                    } else {
                        let _e1940 = function_1((((_e1886 + (0.004f * _e1915)) * 381f) + 368.89f), ((_e1855 - floor(_e1855)) * 997f), 997f);
                        phi_14939_ = (_e1933 * (_e1940 - 0.5f));
                    }
                    let _e1944 = phi_14939_;
                    let _e1946 = (_e1855 + (0.11f * _e1886));
                    let _e1948 = (1.32f - (_e650 * 1189.5f));
                    if (_e1948 != _e1948) {
                        phi_15018_ = true;
                    } else {
                        phi_15018_ = (0f >= _e1948);
                    }
                    let _e1952 = phi_15018_;
                    let _e1953 = select(_e1948, 0f, _e1952);
                    if (_e1953 != _e1953) {
                        phi_15033_ = true;
                    } else {
                        phi_15033_ = (1f <= _e1953);
                    }
                    let _e1957 = phi_15033_;
                    let _e1958 = select(_e1953, 1f, _e1957);
                    let _e1962 = ((_e1958 * _e1958) * (3f - (2f * _e1958)));
                    if (_e1962 <= 0f) {
                        phi_15003_ = 0f;
                    } else {
                        let _e1969 = function_1(((_e1886 * 793f) + 1051.91f), ((_e1946 - floor(_e1946)) * 2843f), 2843f);
                        phi_15003_ = (_e1962 * (_e1969 - 0.5f));
                    }
                    let _e1973 = phi_15003_;
                    let _e1993 = ((((1.65f * _e1884) + (1.35f * _e1915)) + (0.98f * _e1944)) + (0.71f * _e1973));
                    let _e1997 = ((_e1886 + (0.005f * _e1915)) + (0.002f * _e1944));
                    let _e2002 = (((_e1997 - 0.046f) + (0.092f * _e1820)) + (0.039f * _e1851));
                    let _e2016 = exp2((_e1993 - (((2.8f + _e1993) * exp2(((-2450f * _e1997) * _e1997))) + ((1.3f - (1.8f * _e1851)) * exp2(((-6150f * _e2002) * _e2002))))));
                    let _e2018 = ((0.029f * exp2(((((-99f * _e1853) * _e1853) + (1.9f * _e1851)) + (1.4f * _e1820)))) * _e2016);
                    let _e2022 = ((0.009f * exp2(((((-28f * _e1822) * _e1822) + (1.65f * _e1820)) + _e1851))) * (0.48f + (0.52f * _e2016)));
                    phi_14623_ = vec3<f32>((((0.84f * _e2018) + (0.49f * _e2022)) * _e1780), (((0.91f * _e2018) + (0.65f * _e2022)) * _e1780), ((_e2018 + _e2022) * _e1780));
                }
                let _e2035 = phi_14623_;
                let _e2042 = abs(_e434.x);
                let _e2044 = ((_e2042 - 0.23f) * 5f);
                if (_e2044 != _e2044) {
                    phi_15185_ = true;
                } else {
                    phi_15185_ = (0f >= _e2044);
                }
                let _e2048 = phi_15185_;
                let _e2049 = select(_e2044, 0f, _e2048);
                if (_e2049 != _e2049) {
                    phi_15200_ = true;
                } else {
                    phi_15200_ = (1f <= _e2049);
                }
                let _e2053 = phi_15200_;
                let _e2054 = select(_e2049, 1f, _e2053);
                let _e2058 = ((_e2054 * _e2054) * (3f - (2f * _e2054)));
                if (_e2058 <= 0f) {
                    phi_15165_ = vec3<f32>();
                    phi_15166_ = true;
                } else {
                    let _e2063 = ((_e434.y * 89f) + select(-141f, 141f, (_e434.x > 0f)));
                    let _e2065 = ((_e434.z * 89f) + 1691f);
                    let _e2066 = floor(_e2063);
                    let _e2067 = floor(_e2065);
                    let _e2068 = function_(_e2066, _e2067);
                    let _e2070 = ((_e1763 - _e2068) * 16f);
                    if (_e2070 != _e2070) {
                        phi_15225_ = true;
                    } else {
                        phi_15225_ = (0f >= _e2070);
                    }
                    let _e2074 = phi_15225_;
                    let _e2075 = select(_e2070, 0f, _e2074);
                    if (_e2075 != _e2075) {
                        phi_15240_ = true;
                    } else {
                        phi_15240_ = (1f <= _e2075);
                    }
                    let _e2079 = phi_15240_;
                    let _e2080 = select(_e2075, 1f, _e2079);
                    let _e2084 = ((_e2080 * _e2080) * (3f - (2f * _e2080)));
                    if (_e2084 <= 0f) {
                        phi_15159_ = vec3<f32>();
                        phi_15160_ = true;
                    } else {
                        let _e2088 = function_((_e2066 + 31f), (_e2067 - 97f));
                        let _e2089 = (_e2088 * _e2088);
                        let _e2091 = ((_e2089 * _e2089) * _e2089);
                        let _e2093 = (0.00039f + (0.00054f * _e2091));
                        let _e2095 = (0.0015f + (0.00145f * _e2091));
                        let _e2096 = (_e2095 * 89f);
                        let _e2098 = (1f - (_e2095 * 178f));
                        let _e2102 = function_((_e2066 + 73f), _e2067);
                        let _e2104 = (((_e2063 - _e2066) - _e2096) - (_e2098 * _e2102));
                        let _e2109 = function_(_e2066, (_e2067 + 59f));
                        let _e2111 = (((_e2065 - _e2067) - _e2096) - (_e2098 * _e2109));
                        let _e2116 = (((_e434.y * (_e2104 * 0.011235955f)) + (_e434.z * (_e2111 * 0.011235955f))) / _e434.x);
                        let _e2122 = ((0.00012624668f * ((_e2104 * _e2104) + (_e2111 * _e2111))) + (_e2116 * _e2116));
                        let _e2123 = (_e2095 * _e2095);
                        let _e2124 = (_e2122 >= _e2123);
                        if _e2124 {
                            phi_15157_ = vec3<f32>();
                        } else {
                            let _e2125 = (_e2093 * _e2093);
                            let _e2128 = (_e2125 + ((0.27f * _e650) * _e650));
                            let _e2131 = (2.5f * (1f - (_e2122 / _e2123)));
                            if (_e2131 != _e2131) {
                                phi_15265_ = true;
                            } else {
                                phi_15265_ = (0f >= _e2131);
                            }
                            let _e2135 = phi_15265_;
                            let _e2136 = select(_e2131, 0f, _e2135);
                            if (_e2136 != _e2136) {
                                phi_15280_ = true;
                            } else {
                                phi_15280_ = (1f <= _e2136);
                            }
                            let _e2140 = phi_15280_;
                            let _e2141 = select(_e2136, 1f, _e2140);
                            let _e2156 = function_((_e2066 - 53f), (_e2067 + 29f));
                            let _e2157 = (_e2156 - 0.63f);
                            let _e2168 = ((((((((0.052f + (0.48f * _e2091)) * _e2125) / _e2128) * exp2(((-0.72135f * _e2122) / _e2128))) * ((_e2141 * _e2141) * (3f - (2f * _e2141)))) * _e2084) * _e2058) * _e2042);
                            phi_15157_ = vec3<f32>(((1f + (0.48f * _e2157)) * _e2168), ((1f - ((0.32f * _e2157) * _e2157)) * _e2168), ((1f - (0.85f * _e2157)) * _e2168));
                        }
                        let _e2174 = phi_15157_;
                        phi_15159_ = _e2174;
                        phi_15160_ = _e2124;
                    }
                    let _e2176 = phi_15159_;
                    let _e2178 = phi_15160_;
                    phi_15165_ = _e2176;
                    phi_15166_ = _e2178;
                }
                let _e2180 = phi_15165_;
                let _e2182 = phi_15166_;
                let _e2184 = select(_e2180, vec3<f32>(0f, 0f, 0f), vec3(_e2182));
                let _e2191 = abs(_e434.y);
                let _e2193 = ((_e2191 - 0.23f) * 5f);
                if (_e2193 != _e2193) {
                    phi_15428_ = true;
                } else {
                    phi_15428_ = (0f >= _e2193);
                }
                let _e2197 = phi_15428_;
                let _e2198 = select(_e2193, 0f, _e2197);
                if (_e2198 != _e2198) {
                    phi_15443_ = true;
                } else {
                    phi_15443_ = (1f <= _e2198);
                }
                let _e2202 = phi_15443_;
                let _e2203 = select(_e2198, 1f, _e2202);
                let _e2207 = ((_e2203 * _e2203) * (3f - (2f * _e2203)));
                if (_e2207 <= 0f) {
                    phi_15408_ = vec3<f32>();
                    phi_15409_ = true;
                } else {
                    let _e2212 = ((_e434.z * 103f) + select(-141f, 141f, (_e434.y > 0f)));
                    let _e2214 = ((_e434.x * 103f) + 1957f);
                    let _e2215 = floor(_e2212);
                    let _e2216 = floor(_e2214);
                    let _e2217 = function_(_e2215, _e2216);
                    let _e2219 = ((_e1763 - _e2217) * 16f);
                    if (_e2219 != _e2219) {
                        phi_15468_ = true;
                    } else {
                        phi_15468_ = (0f >= _e2219);
                    }
                    let _e2223 = phi_15468_;
                    let _e2224 = select(_e2219, 0f, _e2223);
                    if (_e2224 != _e2224) {
                        phi_15483_ = true;
                    } else {
                        phi_15483_ = (1f <= _e2224);
                    }
                    let _e2228 = phi_15483_;
                    let _e2229 = select(_e2224, 1f, _e2228);
                    let _e2233 = ((_e2229 * _e2229) * (3f - (2f * _e2229)));
                    if (_e2233 <= 0f) {
                        phi_15402_ = vec3<f32>();
                        phi_15403_ = true;
                    } else {
                        let _e2237 = function_((_e2215 + 31f), (_e2216 - 97f));
                        let _e2238 = (_e2237 * _e2237);
                        let _e2240 = ((_e2238 * _e2238) * _e2238);
                        let _e2242 = (0.00039f + (0.00054f * _e2240));
                        let _e2244 = (0.0015f + (0.00145f * _e2240));
                        let _e2245 = (_e2244 * 103f);
                        let _e2247 = (1f - (_e2244 * 206f));
                        let _e2251 = function_((_e2215 + 73f), _e2216);
                        let _e2253 = (((_e2212 - _e2215) - _e2245) - (_e2247 * _e2251));
                        let _e2258 = function_(_e2215, (_e2216 + 59f));
                        let _e2260 = (((_e2214 - _e2216) - _e2245) - (_e2247 * _e2258));
                        let _e2265 = (((_e434.z * (_e2253 * 0.009708738f)) + (_e434.x * (_e2260 * 0.009708738f))) / _e434.y);
                        let _e2271 = ((0.000094259594f * ((_e2253 * _e2253) + (_e2260 * _e2260))) + (_e2265 * _e2265));
                        let _e2272 = (_e2244 * _e2244);
                        let _e2273 = (_e2271 >= _e2272);
                        if _e2273 {
                            phi_15400_ = vec3<f32>();
                        } else {
                            let _e2274 = (_e2242 * _e2242);
                            let _e2277 = (_e2274 + ((0.27f * _e650) * _e650));
                            let _e2280 = (2.5f * (1f - (_e2271 / _e2272)));
                            if (_e2280 != _e2280) {
                                phi_15508_ = true;
                            } else {
                                phi_15508_ = (0f >= _e2280);
                            }
                            let _e2284 = phi_15508_;
                            let _e2285 = select(_e2280, 0f, _e2284);
                            if (_e2285 != _e2285) {
                                phi_15523_ = true;
                            } else {
                                phi_15523_ = (1f <= _e2285);
                            }
                            let _e2289 = phi_15523_;
                            let _e2290 = select(_e2285, 1f, _e2289);
                            let _e2305 = function_((_e2215 - 53f), (_e2216 + 29f));
                            let _e2306 = (_e2305 - 0.63f);
                            let _e2317 = ((((((((0.052f + (0.48f * _e2240)) * _e2274) / _e2277) * exp2(((-0.72135f * _e2271) / _e2277))) * ((_e2290 * _e2290) * (3f - (2f * _e2290)))) * _e2233) * _e2207) * _e2191);
                            phi_15400_ = vec3<f32>(((1f + (0.48f * _e2306)) * _e2317), ((1f - ((0.32f * _e2306) * _e2306)) * _e2317), ((1f - (0.85f * _e2306)) * _e2317));
                        }
                        let _e2323 = phi_15400_;
                        phi_15402_ = _e2323;
                        phi_15403_ = _e2273;
                    }
                    let _e2325 = phi_15402_;
                    let _e2327 = phi_15403_;
                    phi_15408_ = _e2325;
                    phi_15409_ = _e2327;
                }
                let _e2329 = phi_15408_;
                let _e2331 = phi_15409_;
                let _e2333 = select(_e2329, vec3<f32>(0f, 0f, 0f), vec3(_e2331));
                let _e2340 = abs(_e434.z);
                let _e2342 = ((_e2340 - 0.23f) * 5f);
                if (_e2342 != _e2342) {
                    phi_15671_ = true;
                } else {
                    phi_15671_ = (0f >= _e2342);
                }
                let _e2346 = phi_15671_;
                let _e2347 = select(_e2342, 0f, _e2346);
                if (_e2347 != _e2347) {
                    phi_15686_ = true;
                } else {
                    phi_15686_ = (1f <= _e2347);
                }
                let _e2351 = phi_15686_;
                let _e2352 = select(_e2347, 1f, _e2351);
                let _e2356 = ((_e2352 * _e2352) * (3f - (2f * _e2352)));
                if (_e2356 <= 0f) {
                    phi_15651_ = vec3<f32>();
                    phi_15652_ = true;
                } else {
                    let _e2361 = ((_e434.x * 76f) + select(-141f, 141f, (_e434.z > 0f)));
                    let _e2363 = ((_e434.y * 76f) + 1444f);
                    let _e2364 = floor(_e2361);
                    let _e2365 = floor(_e2363);
                    let _e2366 = function_(_e2364, _e2365);
                    let _e2368 = ((_e1763 - _e2366) * 16f);
                    if (_e2368 != _e2368) {
                        phi_15711_ = true;
                    } else {
                        phi_15711_ = (0f >= _e2368);
                    }
                    let _e2372 = phi_15711_;
                    let _e2373 = select(_e2368, 0f, _e2372);
                    if (_e2373 != _e2373) {
                        phi_15726_ = true;
                    } else {
                        phi_15726_ = (1f <= _e2373);
                    }
                    let _e2377 = phi_15726_;
                    let _e2378 = select(_e2373, 1f, _e2377);
                    let _e2382 = ((_e2378 * _e2378) * (3f - (2f * _e2378)));
                    if (_e2382 <= 0f) {
                        phi_15645_ = vec3<f32>();
                        phi_15646_ = true;
                    } else {
                        let _e2386 = function_((_e2364 + 31f), (_e2365 - 97f));
                        let _e2387 = (_e2386 * _e2386);
                        let _e2389 = ((_e2387 * _e2387) * _e2387);
                        let _e2391 = (0.00039f + (0.00054f * _e2389));
                        let _e2393 = (0.0015f + (0.00145f * _e2389));
                        let _e2394 = (_e2393 * 76f);
                        let _e2396 = (1f - (_e2393 * 152f));
                        let _e2400 = function_((_e2364 + 73f), _e2365);
                        let _e2402 = (((_e2361 - _e2364) - _e2394) - (_e2396 * _e2400));
                        let _e2407 = function_(_e2364, (_e2365 + 59f));
                        let _e2409 = (((_e2363 - _e2365) - _e2394) - (_e2396 * _e2407));
                        let _e2414 = (((_e434.x * (_e2402 * 0.013157895f)) + (_e434.y * (_e2409 * 0.013157895f))) / _e434.z);
                        let _e2420 = ((0.0001731302f * ((_e2402 * _e2402) + (_e2409 * _e2409))) + (_e2414 * _e2414));
                        let _e2421 = (_e2393 * _e2393);
                        let _e2422 = (_e2420 >= _e2421);
                        if _e2422 {
                            phi_15643_ = vec3<f32>();
                        } else {
                            let _e2423 = (_e2391 * _e2391);
                            let _e2426 = (_e2423 + ((0.27f * _e650) * _e650));
                            let _e2429 = (2.5f * (1f - (_e2420 / _e2421)));
                            if (_e2429 != _e2429) {
                                phi_15751_ = true;
                            } else {
                                phi_15751_ = (0f >= _e2429);
                            }
                            let _e2433 = phi_15751_;
                            let _e2434 = select(_e2429, 0f, _e2433);
                            if (_e2434 != _e2434) {
                                phi_15766_ = true;
                            } else {
                                phi_15766_ = (1f <= _e2434);
                            }
                            let _e2438 = phi_15766_;
                            let _e2439 = select(_e2434, 1f, _e2438);
                            let _e2454 = function_((_e2364 - 53f), (_e2365 + 29f));
                            let _e2455 = (_e2454 - 0.63f);
                            let _e2466 = ((((((((0.052f + (0.48f * _e2389)) * _e2423) / _e2426) * exp2(((-0.72135f * _e2420) / _e2426))) * ((_e2439 * _e2439) * (3f - (2f * _e2439)))) * _e2382) * _e2356) * _e2340);
                            phi_15643_ = vec3<f32>(((1f + (0.48f * _e2455)) * _e2466), ((1f - ((0.32f * _e2455) * _e2455)) * _e2466), ((1f - (0.85f * _e2455)) * _e2466));
                        }
                        let _e2472 = phi_15643_;
                        phi_15645_ = _e2472;
                        phi_15646_ = _e2422;
                    }
                    let _e2474 = phi_15645_;
                    let _e2476 = phi_15646_;
                    phi_15651_ = _e2474;
                    phi_15652_ = _e2476;
                }
                let _e2478 = phi_15651_;
                let _e2480 = phi_15652_;
                phi_1272_ = (_e636 + (vec3<f32>((((0.0031f + _e2035.x) + _e2184.x) + _e2333.x), (((0.0047f + _e2035.y) + _e2184.y) + _e2333.y), (((0.0078f + _e2035.z) + _e2184.z) + _e2333.z)) + select(_e2478, vec3<f32>(0f, 0f, 0f), vec3(_e2480))));
            } else {
                phi_1272_ = _e636;
            }
            let _e2487 = phi_1272_;
            phi_1288_ = vec3<f32>((_e1691.x + (_e2487.x * _e1744)), (_e1691.y + (_e2487.y * _e1744)), (_e1691.z + (_e2487.z * _e1744)));
        } else {
            phi_1288_ = _e1691;
        }
        let _e2502 = phi_1288_;
        phi_1289_ = _e2502;
    } else {
        phi_1289_ = _e1691;
    }
    let _e2504 = phi_1289_;
    let _e2507 = select(0f, _e2504.x, (_e2504.x > 0f));
    let _e2510 = select(0f, _e2504.y, (_e2504.y > 0f));
    let _e2513 = select(0f, _e2504.z, (_e2504.z > 0f));
    let _e2515 = select(65504f, _e2507, (_e2507 < 65504f));
    let _e2517 = select(65504f, _e2510, (_e2510 < 65504f));
    let _e2519 = select(65504f, _e2513, (_e2513 < 65504f));
    if (_e411 == 0f) {
        let _e2521 = (_e416 == 0f);
        if _e2521 {
            phi_1347_ = vec4<f32>(_e2515, _e2517, _e2519, 1f);
        } else {
            phi_1347_ = vec4<f32>();
        }
        let _e2524 = phi_1347_;
        phi_1349_ = _e2524;
        phi_1350_ = !(_e2521);
    } else {
        phi_1349_ = vec4<f32>();
        phi_1350_ = true;
    }
    let _e2527 = phi_1349_;
    let _e2529 = phi_1350_;
    if _e2529 {
        let _e2530 = textureLoad(global_5, _e432, 0u);
        let _e2532 = (_e2530.w + 1f);
        phi_1371_ = (_e2530 + vec4<f32>(((_e2515 - _e2530.x) / _e2532), ((_e2517 - _e2530.y) / _e2532), ((_e2519 - _e2530.z) / _e2532), 1f));
    } else {
        phi_1371_ = _e2527;
    }
    let _e2545 = phi_1371_;
    global_6 = _e2545;
    return;
}

fn function_6(param_23: f32, param_24: f32, param_25: f32) -> vec2<f32> {
    let _e394 = (param_25 * param_25);
    let _e397 = sqrt((_e394 + (param_23 * param_23)));
    let _e400 = sqrt((_e394 + (param_24 * param_24)));
    let _e402 = (_e397 + _e400);
    let _e403 = ((param_23 + param_24) / _e402);
    let _e409 = (((0.5f * (1f - (_e403 * _e403))) * _e402) / (_e397 * _e400));
    let _e410 = (_e394 + 16f);
    let _e413 = (_e394 / (_e410 * sqrt(_e410)));
    return vec2<f32>((_e409 - _e413), (((_e409 * _e397) / _e402) - (0.5f * _e413)));
}

fn function_7() {
    var phi_15789_: bool;
    var phi_2371_: u32;
    var phi_2372_: f32;
    var phi_2373_: f32;
    var phi_2406_: bool;
    var phi_2418_: bool;
    var phi_2420_: vec2<f32>;
    var phi_2423_: vec4<f32>;
    var phi_2425_: u32;
    var phi_2427_: vec4<f32>;
    var phi_2429_: vec4<f32>;
    var phi_2477_: bool;
    var phi_2478_: bool;
    var phi_2479_: bool;
    var phi_2495_: bool;
    var phi_2496_: bool;
    var phi_15804_: bool;
    var phi_2520_: bool;
    var phi_15819_: bool;
    var phi_2526_: f32;
    var phi_2527_: f32;
    var phi_15834_: bool;
    var phi_15849_: bool;
    var phi_2692_: bool;
    var phi_2705_: bool;
    var phi_2706_: bool;
    var phi_15864_: bool;
    var phi_2925_: vec4<f32>;
    var phi_2926_: vec4<f32>;
    var phi_2927_: bool;
    var phi_2928_: vec4<f32>;
    var phi_2929_: vec4<f32>;
    var phi_2930_: bool;
    var phi_2934_: vec4<f32>;
    var phi_2935_: vec4<f32>;
    var phi_2936_: bool;
    var phi_2937_: vec4<f32>;
    var phi_2938_: vec4<f32>;
    var phi_2939_: bool;
    var phi_2948_: bool;
    var phi_15879_: bool;
    var phi_15894_: bool;
    var phi_2966_: bool;
    var phi_2968_: bool;
    var phi_2969_: bool;
    var phi_2970_: bool;
    var phi_2971_: bool;
    var phi_2992_: bool;
    var phi_2993_: bool;
    var phi_2994_: bool;
    var phi_2995_: bool;
    var phi_3062_: vec4<f32>;
    var phi_3063_: f32;
    var phi_15909_: bool;
    var phi_15924_: bool;
    var phi_3271_: f32;
    var phi_3281_: bool;
    var phi_3290_: bool;
    var phi_3291_: bool;
    var phi_15939_: bool;
    var phi_3308_: f32;
    var phi_3309_: f32;
    var phi_15969_: bool;
    var phi_3521_: vec4<f32>;
    var phi_3522_: vec4<f32>;
    var phi_15954_: bool;
    var phi_3421_: vec4<f32>;
    var phi_3523_: vec4<f32>;
    var phi_15984_: bool;
    var phi_15999_: bool;
    var phi_3630_: f32;
    var phi_3631_: f32;
    var phi_3632_: f32;
    var phi_16023_: bool;
    var phi_16038_: bool;
    var phi_16053_: bool;
    var phi_3682_: vec4<f32>;
    var phi_3683_: vec4<f32>;
    var phi_3684_: bool;
    var phi_3685_: vec4<f32>;
    var phi_3686_: bool;
    var phi_3690_: vec4<f32>;
    var phi_3691_: bool;
    var phi_3692_: vec4<f32>;
    var phi_3693_: bool;
    var phi_3694_: bool;
    var phi_3695_: vec4<f32>;
    var phi_3696_: bool;
    var phi_3697_: bool;
    var phi_3706_: vec4<f32>;
    var phi_3716_: vec2<f32>;
    var phi_3717_: vec2<f32>;
    var phi_3718_: vec4<f32>;
    var phi_3740_: vec4<f32>;
    var phi_3741_: u32;
    var phi_3743_: vec4<f32>;
    var phi_3744_: u32;
    var phi_3745_: bool;
    var phi_3746_: bool;
    var phi_3747_: vec4<f32>;
    var phi_3748_: vec2<f32>;
    var phi_3751_: vec4<f32>;
    var phi_3752_: u32;
    var phi_3754_: bool;
    var phi_3755_: bool;
    var phi_3756_: bool;
    var phi_3758_: vec4<f32>;
    var phi_3759_: f32;
    var phi_3760_: f32;
    var phi_3761_: f32;
    var phi_3762_: f32;
    var phi_3763_: f32;
    var phi_3764_: f32;
    var phi_3765_: f32;
    var phi_3766_: f32;
    var phi_3767_: f32;
    var phi_3768_: f32;
    var phi_3769_: f32;
    var phi_3770_: f32;
    var phi_3771_: f32;
    var phi_3772_: f32;
    var phi_3773_: vec2<f32>;
    var phi_3776_: vec4<f32>;
    var phi_3777_: u32;
    var phi_3779_: vec4<f32>;
    var phi_3780_: vec4<f32>;
    var phi_3781_: bool;
    var phi_3782_: bool;
    var phi_3783_: bool;
    var phi_3784_: bool;
    var phi_3786_: vec4<f32>;
    var phi_3787_: f32;
    var phi_3788_: f32;
    var phi_3789_: f32;
    var phi_3790_: f32;
    var phi_3791_: f32;
    var phi_3792_: f32;
    var phi_3793_: f32;
    var phi_3794_: f32;
    var phi_3795_: f32;
    var phi_3796_: f32;
    var phi_3797_: f32;
    var phi_3798_: f32;
    var phi_3799_: f32;
    var phi_3800_: f32;
    var phi_3801_: vec2<f32>;
    var phi_2424_: vec4<f32>;
    var phi_2426_: u32;
    var phi_2430_: vec4<f32>;
    var phi_3803_: vec4<f32>;
    var phi_3804_: bool;
    var phi_3805_: bool;
    var phi_3806_: bool;
    var phi_3808_: bool;
    var phi_3809_: bool;
    var local: bool;
    var local_1: vec4<f32>;
    var phi_3814_: type_16;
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
    var phi_3969_: type_16;
    var local_42: bool;
    var local_43: vec4<f32>;
    var phi_3985_: type_16;
    var local_44: vec4<f32>;
    var local_45: vec4<f32>;
    var phi_3993_: type_16;
    var local_46: vec4<f32>;
    var phi_4004_: type_16;
    var phi_4009_: type_16;

    let _e391 = global;
    let _e396 = global_1.member.member_4[2u];
    let _e402 = global_1.member.member_4[3u];
    let _e408 = global_1.member.member[0u];
    let _e413 = global_1.member.member[1u];
    let _e416 = (((2f * (_e391.x + _e396)) - _e408) / _e413);
    let _e417 = ((_e413 - (2f * (_e391.y + _e402))) / _e413);
    let _e421 = global_1.member.member_1[0u];
    let _e425 = global_1.member.member_1[1u];
    let _e429 = global_1.member.member_1[2u];
    let _e430 = sin(_e429);
    let _e431 = cos(_e429);
    let _e434 = select(_e431, 0f, (abs(_e431) < 0.0000001f));
    let _e435 = (_e421 * _e421);
    let _e436 = (1f - _e435);
    if (_e436 != _e436) {
        phi_15789_ = true;
    } else {
        phi_15789_ = (0f >= _e436);
    }
    let _e440 = phi_15789_;
    let _e442 = sqrt(select(_e436, 0f, _e440));
    let _e443 = (1f + _e442);
    let _e444 = (1f - _e442);
    let _e447 = ((_e425 - _e443) * (_e425 - _e444));
    let _e448 = (_e425 * _e425);
    let _e451 = (_e448 + ((_e435 * _e434) * _e434));
    let _e452 = (_e448 + _e435);
    let _e457 = ((_e452 * _e452) - (((_e435 * _e447) * _e430) * _e430));
    let _e461 = global_1.member.member_5[0u];
    let _e466 = global_1.member.member_5[1u];
    let _e472 = global_1.member.member[2u];
    let _e473 = (((_e416 * _e461) - (_e417 * _e466)) * _e472);
    let _e477 = (((_e416 * _e466) + (_e417 * _e461)) * _e472);
    let _e483 = (1f / sqrt(((1f + (_e473 * _e473)) + (_e477 * _e477))));
    let _e487 = global_1.member.member_2[1u];
    let _e488 = cos(_e487);
    let _e489 = sin(_e487);
    let _e493 = global_1.member.member_2[0u];
    let _e494 = cos(_e493);
    let _e495 = sin(_e493);
    let _e497 = (_e488 - (_e477 * _e489));
    let _e501 = (((_e473 * _e495) - (_e497 * _e494)) * _e483);
    let _e509 = (((_e473 * _e494) + (_e497 * _e495)) * _e483);
    let _e513 = global_1.member.member_2[2u];
    let _e517 = global_1.member.member_2[3u];
    let _e523 = (1f / sqrt(((1f - (_e513 * _e513)) - (_e517 * _e517))));
    let _e526 = ((_e517 * _e501) + (_e513 * _e509));
    let _e531 = (_e523 * (1f - ((_e523 * _e526) / (_e523 + 1f))));
    let _e536 = (-((-((_e489 + (_e477 * _e488))) * _e483)) * sqrt(_e451));
    let _e541 = (((_e531 * _e513) - _e509) * sqrt((_e457 / _e451)));
    let _e542 = (_e430 * _e541);
    let _e543 = (_e447 * _e451);
    let _e549 = (2f * _e421);
    let _e553 = (((sqrt((_e543 / _e457)) * _e523) * (1f - _e526)) + (((_e549 * _e425) * _e542) / _e457));
    let _e554 = (_e421 * _e553);
    let _e555 = (_e536 * _e536);
    let _e558 = (_e554 * _e554);
    let _e561 = (_e555 + ((_e434 * _e434) * ((_e541 * _e541) - _e558)));
    let _e563 = (_e541 - (_e554 * _e430));
    let _e565 = (_e561 + (_e542 * _e542));
    let _e568 = (3f * (_e555 + (_e563 * _e563)));
    let _e570 = ((2f * _e435) * _e561);
    let _e584 = global_1.member.member_4[1u];
    if (_e584 < 0.5f) {
        phi_2371_ = 96u;
        phi_2372_ = 0.48f;
        phi_2373_ = 0.3f;
    } else {
        let _e586 = (_e584 < 1.5f);
        phi_2371_ = select(320u, 160u, _e586);
        phi_2372_ = select(0.17f, 0.32f, _e586);
        phi_2373_ = select(0.1f, 0.19f, _e586);
    }
    let _e591 = phi_2371_;
    let _e593 = phi_2372_;
    let _e595 = phi_2373_;
    let _e596 = (2f * _e558);
    let _e601 = (_e595 / sqrt(((_e565 + _e596) + (_e553 * _e553))));
    let _e602 = (1f / _e443);
    let _e606 = global_1.member.member_3[0u];
    let _e607 = (1f / _e606);
    let _e611 = global_1.member.member_3[1u];
    let _e612 = (1f / _e611);
    let _e613 = (_e558 - _e565);
    let _e618 = (_e602 * (_e613 + (_e602 * (_e568 - (_e570 * _e602)))));
    let _e622 = global_1.member.member_3[3u];
    if (_e622 > 0.5f) {
        phi_2406_ = (_e622 < 2.5f);
    } else {
        phi_2406_ = false;
    }
    let _e626 = phi_2406_;
    if (_e622 > 2.5f) {
        let _e631 = global_1.member.member_5[2u];
        phi_2418_ = (_e631 > 0f);
    } else {
        phi_2418_ = false;
    }
    let _e634 = phi_2418_;
    phi_2420_ = vec2<f32>(0f, 0f);
    phi_2423_ = vec4<f32>(((((_e531 * _e517) - _e501) * sqrt(_e543)) / _e448), (-(_e434) * _e536), -(_e541), (_e430 * _e536));
    phi_2425_ = 0u;
    phi_2427_ = vec4<f32>(0f, 0f, 0f, 0f);
    phi_2429_ = vec4<f32>((1f / _e425), _e430, 0f, _e434);
    loop {
        let _e636 = phi_2420_;
        let _e638 = phi_2423_;
        let _e640 = phi_2425_;
        let _e642 = phi_2427_;
        let _e644 = phi_2429_;
        local_10 = _e644;
        local_27 = _e644;
        local_28 = _e644;
        local_29 = _e644;
        local_43 = _e642;
        local_44 = _e642;
        local_46 = _e642;
        let _e645 = (_e640 < _e591);
        if _e645 {
            let _e646 = -(_e565);
            let _e650 = (_e646 - ((_e596 * _e644.w) * _e644.w));
            let _e656 = (_e644.x * (_e613 + (_e644.x * (_e568 - (_e570 * _e644.x)))));
            let _e658 = (_e650 * _e644.y);
            let _e660 = (_e650 * _e644.z);
            let _e662 = ((_e650 + _e558) * _e644.w);
            if (_e644.x >= _e607) {
                if (_e638.x >= 0f) {
                    if (_e656 >= 0f) {
                        phi_2477_ = (_e618 < 0f);
                    } else {
                        phi_2477_ = true;
                    }
                    let _e670 = phi_2477_;
                    phi_2478_ = _e670;
                } else {
                    phi_2478_ = true;
                }
                let _e672 = phi_2478_;
                phi_2479_ = _e672;
            } else {
                phi_2479_ = true;
            }
            let _e674 = phi_2479_;
            if _e674 {
                if _e626 {
                    if (_e642.x == 0f) {
                        phi_2495_ = true;
                    } else {
                        phi_2495_ = (_e622 > 1.5f);
                    }
                    let _e679 = phi_2495_;
                    phi_2496_ = _e679;
                } else {
                    phi_2496_ = false;
                }
                let _e681 = phi_2496_;
                let _e682 = (_e602 - _e644.x);
                if (_e682 != _e682) {
                    phi_15804_ = true;
                } else {
                    phi_15804_ = (0.000005f >= _e682);
                }
                let _e686 = phi_15804_;
                let _e687 = select(_e682, 0.000005f, _e686);
                if select(_e634, true, _e681) {
                    if (_e644.x >= _e612) {
                        phi_2520_ = true;
                    } else {
                        phi_2520_ = (_e638.x > 0f);
                    }
                    let _e693 = phi_2520_;
                    if _e693 {
                        if (_e687 != _e687) {
                            phi_15819_ = true;
                        } else {
                            phi_15819_ = (_e644.x <= _e687);
                        }
                        let _e697 = phi_15819_;
                        phi_2526_ = select(_e687, _e644.x, _e697);
                    } else {
                        phi_2526_ = _e687;
                    }
                    let _e700 = phi_2526_;
                    phi_2527_ = _e700;
                } else {
                    phi_2527_ = _e687;
                }
                let _e702 = phi_2527_;
                let _e708 = (abs(_e638.x) + ((0.5f * _e601) * abs(_e656)));
                if (_e708 != _e708) {
                    phi_15834_ = true;
                } else {
                    phi_15834_ = (0.000000000001f >= _e708);
                }
                let _e713 = phi_15834_;
                let _e715 = ((_e593 * _e702) / select(_e708, 0.000000000001f, _e713));
                if (_e601 != _e601) {
                    phi_15849_ = true;
                } else {
                    phi_15849_ = (_e715 <= _e601);
                }
                let _e719 = phi_15849_;
                let _e720 = select(_e601, _e715, _e719);
                let _e721 = (_e720 * _e720);
                let _e722 = (_e638.x * _e720);
                let _e724 = (_e638.y * _e720);
                let _e726 = (_e638.z * _e720);
                let _e728 = (_e638.w * _e720);
                let _e737 = (0.125f * _e721);
                let _e742 = ((_e644.x + (_e722 * 0.5f)) + (_e656 * _e737));
                let _e745 = ((_e644.w + (_e728 * 0.5f)) + (_e662 * _e737));
                let _e748 = (_e646 - ((_e596 * _e745) * _e745));
                let _e753 = (_e742 * (_e613 + (_e742 * (_e568 - (_e570 * _e742)))));
                let _e754 = (_e748 * ((_e644.y + (_e724 * 0.5f)) + (_e658 * _e737)));
                let _e755 = (_e748 * ((_e644.z + (_e726 * 0.5f)) + (_e660 * _e737)));
                let _e757 = ((_e748 + _e558) * _e745);
                let _e762 = (0.5f * _e721);
                let _e767 = ((_e644.x + _e722) + (_e753 * _e762));
                let _e770 = ((_e644.w + _e728) + (_e757 * _e762));
                let _e773 = (_e646 - ((_e596 * _e770) * _e770));
                let _e791 = (_e721 * 0.16666667f);
                let _e792 = ((_e656 + (_e753 * 2f)) * _e791);
                let _e793 = ((_e658 + (_e754 * 2f)) * _e791);
                let _e794 = ((_e660 + (_e755 * 2f)) * _e791);
                let _e795 = ((_e662 + (_e757 * 2f)) * _e791);
                let _e808 = (_e720 * 0.16666667f);
                let _e809 = (((_e656 + (_e753 * 4f)) + (_e767 * (_e613 + (_e767 * (_e568 - (_e570 * _e767)))))) * _e808);
                let _e810 = (((_e658 + (_e754 * 4f)) + (_e773 * ((_e644.y + _e724) + (_e754 * _e762)))) * _e808);
                let _e811 = (((_e660 + (_e755 * 4f)) + (_e773 * ((_e644.z + _e726) + (_e755 * _e762)))) * _e808);
                let _e812 = (((_e662 + (_e757 * 4f)) + ((_e773 + _e558) * _e770)) * _e808);
                let _e813 = (_e722 + _e792);
                let _e816 = (_e728 + _e795);
                let _e817 = (_e644.x + _e813);
                let _e818 = (_e644.w + _e816);
                let _e820 = (_e644 + vec4<f32>(_e813, (_e724 + _e793), (_e726 + _e794), _e816));
                let _e825 = (_e809 * _e720);
                let _e826 = (_e810 * _e720);
                let _e827 = (_e811 * _e720);
                let _e828 = (_e812 * _e720);
                let _e829 = ((_e792 * 3f) - _e825);
                let _e830 = ((_e793 * 3f) - _e826);
                let _e831 = ((_e794 * 3f) - _e827);
                let _e832 = ((_e795 * 3f) - _e828);
                let _e837 = (_e825 - (_e792 * 2f));
                let _e838 = (_e826 - (_e793 * 2f));
                let _e839 = (_e827 - (_e794 * 2f));
                let _e840 = (_e828 - (_e795 * 2f));
                if _e681 {
                    if (_e644.w > 0f) {
                        phi_2692_ = (_e818 > 0f);
                    } else {
                        phi_2692_ = true;
                    }
                    let _e845 = phi_2692_;
                    if _e845 {
                        if (_e644.w < 0f) {
                            phi_2705_ = (_e818 >= 0f);
                        } else {
                            phi_2705_ = false;
                        }
                        let _e849 = phi_2705_;
                        phi_2706_ = _e849;
                    } else {
                        phi_2706_ = true;
                    }
                    let _e851 = phi_2706_;
                    if _e851 {
                        let _e853 = (_e644.w / (_e644.w - _e818));
                        let _e867 = (_e853 - ((_e644.w + (_e853 * (_e728 + (_e853 * (_e832 + (_e853 * _e840)))))) / (_e728 + (_e853 * ((2f * _e832) + ((3f * _e853) * _e840))))));
                        let _e869 = select(_e867, 0f, (_e867 < 0f));
                        let _e871 = select(_e869, 1f, (_e869 > 1f));
                        let _e887 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e871)) * _e871)) * _e871));
                        if (_e887 >= _e612) {
                            if (_e887 <= _e607) {
                                let _e894 = (0.11270166f * _e871);
                                let _e905 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e894)) * _e894)) * _e894));
                                let _e912 = (2f * _e553);
                                let _e913 = (_e421 * _e542);
                                let _e917 = ((_e905 * (_e912 - (_e913 * _e905))) / ((1f - (_e443 * _e905)) * (1f - (_e444 * _e905))));
                                let _e918 = (_e421 * (_e644.w + ((_e728 + ((_e832 + (_e840 * _e894)) * _e894)) * _e894)));
                                let _e928 = (0.5f * _e871);
                                let _e939 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e928)) * _e928)) * _e928));
                                let _e949 = ((_e939 * (_e912 - (_e913 * _e939))) / ((1f - (_e443 * _e939)) * (1f - (_e444 * _e939))));
                                let _e950 = (_e421 * (_e644.w + ((_e728 + ((_e832 + (_e840 * _e928)) * _e928)) * _e928)));
                                let _e961 = (0.88729835f * _e871);
                                let _e972 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e961)) * _e961)) * _e961));
                                let _e982 = ((_e972 * (_e912 - (_e913 * _e972))) / ((1f - (_e443 * _e972)) * (1f - (_e444 * _e972))));
                                let _e983 = (_e421 * (_e644.w + ((_e728 + ((_e832 + (_e840 * _e961)) * _e961)) * _e961)));
                                let _e1003 = ((_e720 * _e871) * 0.055555556f);
                                let _e1011 = global_1.member.member_1[3u];
                                let _e1016 = (_e887 * sqrt(_e887));
                                let _e1020 = ((1f - (3f * _e887)) + (_e549 * _e1016));
                                if (_e1020 != _e1020) {
                                    phi_15864_ = true;
                                } else {
                                    phi_15864_ = (0f >= _e1020);
                                }
                                let _e1024 = phi_15864_;
                                let _e1032 = vec4<f32>((1f / _e887), ((_e1011 + atan2((_e644.z + ((_e726 + ((_e831 + (_e839 * _e871)) * _e871)) * _e871)), (_e644.y + ((_e724 + ((_e830 + (_e838 * _e871)) * _e871)) * _e871)))) - (_e636.x + ((((_e421 * (_e917 + _e982)) * 5f) + ((_e421 * _e949) * 8f)) * _e1003))), (sqrt(select(_e1020, 0f, _e1024)) / (_e553 + ((_e554 - _e542) * _e1016))), (_e636.y + ((((((_e553 * ((1f / (_e905 * _e905)) + (_e918 * _e918))) + ((2f / _e905) * (_e553 + _e917))) + ((_e553 * ((1f / (_e972 * _e972)) + (_e983 * _e983))) + ((2f / _e972) * (_e553 + _e982)))) * 5f) + (((_e553 * ((1f / (_e939 * _e939)) + (_e950 * _e950))) + ((2f / _e939) * (_e553 + _e949))) * 8f)) * _e1003)));
                                phi_2925_ = _e1032;
                                phi_2926_ = _e1032;
                                phi_2927_ = (_e642.x <= 0f);
                            } else {
                                phi_2925_ = vec4<f32>();
                                phi_2926_ = _e642;
                                phi_2927_ = true;
                            }
                            let _e1037 = phi_2925_;
                            let _e1039 = phi_2926_;
                            let _e1041 = phi_2927_;
                            phi_2928_ = _e1037;
                            phi_2929_ = _e1039;
                            phi_2930_ = _e1041;
                        } else {
                            phi_2928_ = vec4<f32>();
                            phi_2929_ = _e642;
                            phi_2930_ = true;
                        }
                        let _e1043 = phi_2928_;
                        let _e1045 = phi_2929_;
                        let _e1047 = phi_2930_;
                        phi_2934_ = _e1045;
                        phi_2935_ = _e1043;
                        phi_2936_ = _e1047;
                    } else {
                        phi_2934_ = _e642;
                        phi_2935_ = vec4<f32>();
                        phi_2936_ = true;
                    }
                    let _e1049 = phi_2934_;
                    let _e1051 = phi_2935_;
                    let _e1053 = phi_2936_;
                    phi_2937_ = _e1049;
                    phi_2938_ = _e1051;
                    phi_2939_ = _e1053;
                } else {
                    phi_2937_ = _e642;
                    phi_2938_ = vec4<f32>();
                    phi_2939_ = true;
                }
                let _e1055 = phi_2937_;
                let _e1057 = phi_2938_;
                let _e1059 = phi_2939_;
                if _e1059 {
                    let _e1060 = (_e817 >= _e602);
                    if _e1060 {
                        phi_2948_ = true;
                    } else {
                        phi_2948_ = (_e817 <= 0f);
                    }
                    let _e1063 = phi_2948_;
                    if _e634 {
                        if (_e1055.w < 1f) {
                            let _e1066 = (_e644.x != _e644.x);
                            if _e1066 {
                                phi_15879_ = true;
                            } else {
                                phi_15879_ = (_e817 >= _e644.x);
                            }
                            let _e1069 = phi_15879_;
                            let _e1071 = (select(_e644.x, _e817, _e1069) > _e612);
                            if _e1071 {
                                if _e1066 {
                                    phi_15894_ = true;
                                } else {
                                    phi_15894_ = (_e817 <= _e644.x);
                                }
                                let _e1074 = phi_15894_;
                                phi_2966_ = (select(_e644.x, _e817, _e1074) < _e607);
                            } else {
                                phi_2966_ = bool();
                            }
                            let _e1078 = phi_2966_;
                            phi_2968_ = _e1078;
                            phi_2969_ = !(_e1071);
                        } else {
                            phi_2968_ = bool();
                            phi_2969_ = true;
                        }
                        let _e1081 = phi_2968_;
                        let _e1083 = phi_2969_;
                        phi_2970_ = _e1081;
                        phi_2971_ = _e1083;
                    } else {
                        phi_2970_ = bool();
                        phi_2971_ = true;
                    }
                    let _e1085 = phi_2970_;
                    let _e1087 = phi_2971_;
                    let _e1088 = select(_e1085, false, _e1087);
                    if _e1088 {
                        phi_2995_ = true;
                    } else {
                        if _e1063 {
                            phi_2994_ = false;
                        } else {
                            if _e681 {
                                phi_2993_ = true;
                            } else {
                                if _e634 {
                                    phi_2992_ = true;
                                } else {
                                    phi_2992_ = (_e421 != 0f);
                                }
                                let _e1091 = phi_2992_;
                                phi_2993_ = _e1091;
                            }
                            let _e1093 = phi_2993_;
                            phi_2994_ = _e1093;
                        }
                        let _e1095 = phi_2994_;
                        phi_2995_ = _e1095;
                    }
                    let _e1097 = phi_2995_;
                    if _e1097 {
                        if _e1063 {
                            let _e1099 = select(_e607, _e612, (_e817 <= 0f));
                            let _e1100 = (_e644.x - _e1099);
                            let _e1103 = (_e1100 / (_e1100 - (_e817 - _e1099)));
                            let _e1117 = (_e1103 - ((_e1100 + (_e1103 * (_e722 + (_e1103 * (_e829 + (_e1103 * _e837)))))) / (_e722 + (_e1103 * ((2f * _e829) + ((3f * _e1103) * _e837))))));
                            let _e1119 = select(_e1117, 0f, (_e1117 < 0f));
                            let _e1121 = select(_e1119, 1f, (_e1119 > 1f));
                            phi_3062_ = (_e644 + vec4<f32>(((_e722 + ((_e829 + (_e837 * _e1121)) * _e1121)) * _e1121), ((_e724 + ((_e830 + (_e838 * _e1121)) * _e1121)) * _e1121), ((_e726 + ((_e831 + (_e839 * _e1121)) * _e1121)) * _e1121), ((_e728 + ((_e832 + (_e840 * _e1121)) * _e1121)) * _e1121)));
                            phi_3063_ = _e1121;
                        } else {
                            phi_3062_ = _e820;
                            phi_3063_ = 1f;
                        }
                        let _e1145 = phi_3062_;
                        let _e1147 = phi_3063_;
                        let _e1148 = (0.11270166f * _e1147);
                        let _e1159 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e1148)) * _e1148)) * _e1148));
                        let _e1166 = (2f * _e553);
                        let _e1167 = (_e421 * _e542);
                        let _e1171 = ((_e1159 * (_e1166 - (_e1167 * _e1159))) / ((1f - (_e443 * _e1159)) * (1f - (_e444 * _e1159))));
                        let _e1172 = (_e421 * (_e644.w + ((_e728 + ((_e832 + (_e840 * _e1148)) * _e1148)) * _e1148)));
                        let _e1182 = (0.5f * _e1147);
                        let _e1193 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e1182)) * _e1182)) * _e1182));
                        let _e1203 = ((_e1193 * (_e1166 - (_e1167 * _e1193))) / ((1f - (_e443 * _e1193)) * (1f - (_e444 * _e1193))));
                        let _e1204 = (_e421 * (_e644.w + ((_e728 + ((_e832 + (_e840 * _e1182)) * _e1182)) * _e1182)));
                        let _e1215 = (0.88729835f * _e1147);
                        let _e1226 = (_e644.x + ((_e722 + ((_e829 + (_e837 * _e1215)) * _e1215)) * _e1215));
                        let _e1236 = ((_e1226 * (_e1166 - (_e1167 * _e1226))) / ((1f - (_e443 * _e1226)) * (1f - (_e444 * _e1226))));
                        let _e1237 = (_e421 * (_e644.w + ((_e728 + ((_e832 + (_e840 * _e1215)) * _e1215)) * _e1215)));
                        let _e1256 = (_e720 * _e1147);
                        let _e1257 = (_e1256 * 0.055555556f);
                        let _e1258 = ((((_e421 * (_e1171 + _e1236)) * 5f) + ((_e421 * _e1203) * 8f)) * _e1257);
                        let _e1259 = ((((((_e553 * ((1f / (_e1159 * _e1159)) + (_e1172 * _e1172))) + ((2f / _e1159) * (_e553 + _e1171))) + ((_e553 * ((1f / (_e1226 * _e1226)) + (_e1237 * _e1237))) + ((2f / _e1226) * (_e553 + _e1236)))) * 5f) + (((_e553 * ((1f / (_e1193 * _e1193)) + (_e1204 * _e1204))) + ((2f / _e1193) * (_e553 + _e1203))) * 8f)) * _e1257);
                        if _e1088 {
                            let _e1265 = global_1.member.member_5[3u];
                            let _e1268 = (_e644.w != _e644.w);
                            if _e1268 {
                                phi_15909_ = true;
                            } else {
                                phi_15909_ = (_e1145.w <= _e644.w);
                            }
                            let _e1271 = phi_15909_;
                            if (select(_e644.w, _e1145.w, _e1271) >= (4.8f * _e1265)) {
                                phi_3695_ = vec4<f32>();
                                phi_3696_ = true;
                                phi_3697_ = false;
                            } else {
                                if _e1268 {
                                    phi_15924_ = true;
                                } else {
                                    phi_15924_ = (_e1145.w >= _e644.w);
                                }
                                let _e1276 = phi_15924_;
                                if (select(_e644.w, _e1145.w, _e1276) <= (_e1265 * -4.8f)) {
                                    phi_3692_ = vec4<f32>();
                                    phi_3693_ = true;
                                    phi_3694_ = false;
                                } else {
                                    let _e1281 = (_e1055.w >= 0.99999f);
                                    if _e1281 {
                                        phi_3690_ = vec4<f32>();
                                        phi_3691_ = false;
                                    } else {
                                        let _e1282 = (_e644.w / _e1265);
                                        let _e1283 = (_e1145.w / _e1265);
                                        let _e1285 = select(_e1282, -4f, (_e1282 < -4f));
                                        let _e1287 = select(_e1285, 4f, (_e1285 > 4f));
                                        let _e1289 = select(_e1283, -4f, (_e1283 < -4f));
                                        let _e1291 = select(_e1289, 4f, (_e1289 > 4f));
                                        let _e1292 = function_6(_e1287, _e1291, 0.55f);
                                        let _e1295 = (_e1283 - _e1282);
                                        let _e1298 = abs(_e1295);
                                        let _e1299 = (_e1298 < 0.000001f);
                                        if _e1299 {
                                            phi_3271_ = 1f;
                                        } else {
                                            phi_3271_ = (abs((_e1291 - _e1287)) / _e1298);
                                        }
                                        let _e1302 = phi_3271_;
                                        if (_e1282 > 0f) {
                                            phi_3281_ = (_e1283 > 0f);
                                        } else {
                                            phi_3281_ = true;
                                        }
                                        let _e1307 = phi_3281_;
                                        if _e1307 {
                                            if (_e1282 < 0f) {
                                                phi_3290_ = (_e1283 >= 0f);
                                            } else {
                                                phi_3290_ = false;
                                            }
                                            let _e1311 = phi_3290_;
                                            phi_3291_ = _e1311;
                                        } else {
                                            phi_3291_ = true;
                                        }
                                        let _e1313 = phi_3291_;
                                        if _e1313 {
                                            phi_3309_ = (-(_e1282) / _e1295);
                                        } else {
                                            if _e1299 {
                                                phi_3308_ = 0.5f;
                                            } else {
                                                if (_e1292.x != _e1292.x) {
                                                    phi_15939_ = true;
                                                } else {
                                                    phi_15939_ = (0.000001f >= _e1292.x);
                                                }
                                                let _e1320 = phi_15939_;
                                                phi_3308_ = (((_e1287 - _e1282) / _e1295) + ((_e1302 * _e1292.y) / select(_e1292.x, 0.000001f, _e1320)));
                                            }
                                            let _e1325 = phi_3308_;
                                            phi_3309_ = _e1325;
                                        }
                                        let _e1329 = phi_3309_;
                                        let _e1339 = (_e644.x + ((_e1145.x - _e644.x) * _e1329));
                                        if (_e1339 <= _e612) {
                                            phi_3685_ = vec4<f32>();
                                            phi_3686_ = true;
                                        } else {
                                            if (_e1339 >= _e607) {
                                                phi_3683_ = vec4<f32>();
                                                phi_3684_ = true;
                                            } else {
                                                let _e1344 = (_e1292.x <= 0f);
                                                if _e1344 {
                                                    phi_3682_ = vec4<f32>();
                                                } else {
                                                    let _e1345 = (1f / _e1339);
                                                    if (_e1345 < 8f) {
                                                        if (_e1345 < 4f) {
                                                            let _e1490 = global_1.member.member_6[0u];
                                                            let _e1494 = global_1.member.member_6[1u];
                                                            let _e1496 = ((_e1345 - 2f) * 0.5f);
                                                            if (_e1496 != _e1496) {
                                                                phi_15954_ = true;
                                                            } else {
                                                                phi_15954_ = (0f >= _e1496);
                                                            }
                                                            let _e1500 = phi_15954_;
                                                            let _e1501 = select(_e1496, 0f, _e1500);
                                                            let _e1502 = (1f - _e1501);
                                                            phi_3421_ = vec4<f32>(((_e1490.x * _e1502) + (_e1494.x * _e1501)), ((_e1490.y * _e1502) + (_e1494.y * _e1501)), ((_e1490.z * _e1502) + (_e1494.z * _e1501)), ((_e1490.w * _e1502) + (_e1494.w * _e1501)));
                                                        } else {
                                                            let _e1458 = global_1.member.member_6[1u];
                                                            let _e1462 = global_1.member.member_6[2u];
                                                            let _e1464 = ((_e1345 - 4f) * 0.25f);
                                                            let _e1465 = (1f - _e1464);
                                                            phi_3421_ = vec4<f32>(((_e1458.x * _e1465) + (_e1462.x * _e1464)), ((_e1458.y * _e1465) + (_e1462.y * _e1464)), ((_e1458.z * _e1465) + (_e1462.z * _e1464)), ((_e1458.w * _e1465) + (_e1462.w * _e1464)));
                                                        }
                                                        let _e1525 = phi_3421_;
                                                        phi_3523_ = _e1525;
                                                    } else {
                                                        if (_e1345 < 16f) {
                                                            let _e1423 = global_1.member.member_6[2u];
                                                            let _e1427 = global_1.member.member_6[3u];
                                                            let _e1429 = ((_e1345 - 8f) * 0.125f);
                                                            let _e1430 = (1f - _e1429);
                                                            phi_3522_ = vec4<f32>(((_e1423.x * _e1430) + (_e1427.x * _e1429)), ((_e1423.y * _e1430) + (_e1427.y * _e1429)), ((_e1423.z * _e1430) + (_e1427.z * _e1429)), ((_e1423.w * _e1430) + (_e1427.w * _e1429)));
                                                        } else {
                                                            if (_e1345 < 32f) {
                                                                let _e1389 = global_1.member.member_6[3u];
                                                                let _e1393 = global_1.member.member_6[4u];
                                                                let _e1395 = ((_e1345 - 16f) * 0.0625f);
                                                                let _e1396 = (1f - _e1395);
                                                                phi_3521_ = vec4<f32>(((_e1389.x * _e1396) + (_e1393.x * _e1395)), ((_e1389.y * _e1396) + (_e1393.y * _e1395)), ((_e1389.z * _e1396) + (_e1393.z * _e1395)), ((_e1389.w * _e1396) + (_e1393.w * _e1395)));
                                                            } else {
                                                                let _e1352 = global_1.member.member_6[4u];
                                                                let _e1356 = global_1.member.member_6[5u];
                                                                let _e1358 = ((_e1345 - 32f) * 0.03125f);
                                                                if (_e1358 != _e1358) {
                                                                    phi_15969_ = true;
                                                                } else {
                                                                    phi_15969_ = (1f <= _e1358);
                                                                }
                                                                let _e1362 = phi_15969_;
                                                                let _e1363 = select(_e1358, 1f, _e1362);
                                                                let _e1364 = (1f - _e1363);
                                                                phi_3521_ = vec4<f32>(((_e1352.x * _e1364) + (_e1356.x * _e1363)), ((_e1352.y * _e1364) + (_e1356.y * _e1363)), ((_e1352.z * _e1364) + (_e1356.z * _e1363)), ((_e1352.w * _e1364) + (_e1356.w * _e1363)));
                                                            }
                                                            let _e1419 = phi_3521_;
                                                            phi_3522_ = _e1419;
                                                        }
                                                        let _e1453 = phi_3522_;
                                                        phi_3523_ = _e1453;
                                                    }
                                                    let _e1527 = phi_3523_;
                                                    let _e1534 = sqrt(_e1339);
                                                    let _e1541 = ((1f - (3f * _e1339)) + ((_e549 * _e1339) * _e1534));
                                                    if (_e1541 != _e1541) {
                                                        phi_15984_ = true;
                                                    } else {
                                                        phi_15984_ = (0.000001f >= _e1541);
                                                    }
                                                    let _e1545 = phi_15984_;
                                                    let _e1548 = ((_e553 + (((_e554 - _e542) * _e1339) * _e1534)) / sqrt(select(_e1541, 0.000001f, _e1545)));
                                                    let _e1556 = global_1.member.member_1[3u];
                                                    let _e1563 = global_1.member.member[3u];
                                                    let _e1566 = (((_e1556 + atan2((_e644.z + ((_e1145.z - _e644.z) * _e1329)), (_e644.y + ((_e1145.y - _e644.y) * _e1329)))) - (_e636.x + (_e1258 * _e1329))) - ((1f / ((_e1345 * sqrt(_e1345)) + _e421)) * (_e1563 - (_e636.y + (_e1259 * _e1329)))));
                                                    let _e1567 = log(_e1345);
                                                    let _e1570 = ((3f * _e1566) + (9.5f * _e1567));
                                                    let _e1576 = sin((_e1570 + (0.5f * sin(((_e1566 * 11f) - _e1345)))));
                                                    let _e1582 = sin((((4f * _e1570) + (1.8f * sin(_e1345))) + _e1576));
                                                    let _e1585 = (_e1345 / (6.5f + (1.4f * _e606)));
                                                    let _e1587 = ((_e1585 * _e1585) * _e1585);
                                                    let _e1591 = (_e1548 != _e1548);
                                                    if _e1591 {
                                                        phi_15999_ = true;
                                                    } else {
                                                        phi_15999_ = (0f >= _e1548);
                                                    }
                                                    let _e1594 = phi_15999_;
                                                    let _e1599 = (((((_e1292.x * _e1256) * _e1302) * _e1345) * select(_e1548, 0f, _e1594)) / (_e1265 * _e1527.y));
                                                    if _e1313 {
                                                        let _e1607 = ((_e1567 + (0.048f * _e1576)) + (0.016f * _e1582));
                                                        let _e1613 = sin((((92f * _e1607) + (19f * _e1566)) + (1.2f * _e1582)));
                                                        let _e1625 = (((0.28f * (_e1576 + _e1582)) + (0.42f * _e1613)) + (0.28f * sin((((173f * _e1607) + (32f * _e1566)) + (2.5f * _e1613)))));
                                                        phi_3630_ = (1.5f + (0.16f * _e1599));
                                                        phi_3631_ = _e1625;
                                                        phi_3632_ = (0.32f + (1.9f * exp2((1.95f * _e1625))));
                                                    } else {
                                                        phi_3630_ = (0.18f * _e1599);
                                                        phi_3631_ = ((0.35f * _e1576) + (0.17f * _e1582));
                                                        phi_3632_ = 0.55f;
                                                    }
                                                    let _e1633 = phi_3630_;
                                                    let _e1635 = phi_3631_;
                                                    let _e1637 = phi_3632_;
                                                    let _e1641 = global_1.member.member_5[2u];
                                                    let _e1655 = (_e606 * _e1339);
                                                    let _e1660 = (1f - sqrt(_e1655));
                                                    if (_e1660 != _e1660) {
                                                        phi_16023_ = true;
                                                    } else {
                                                        phi_16023_ = (0f >= _e1660);
                                                    }
                                                    let _e1664 = phi_16023_;
                                                    if _e1591 {
                                                        phi_16038_ = true;
                                                    } else {
                                                        phi_16038_ = (0.000001f >= _e1548);
                                                    }
                                                    let _e1675 = phi_16038_;
                                                    let _e1677 = (((_e1527.z * sqrt(sqrt(((((17.651384f * _e1655) * _e1655) * _e1655) * select(_e1660, 0f, _e1664))))) * (1f + (0.115f * _e1635))) / select(_e1548, 0.000001f, _e1675));
                                                    if (_e1677 != _e1677) {
                                                        phi_16053_ = true;
                                                    } else {
                                                        phi_16053_ = (1.85f <= _e1677);
                                                    }
                                                    let _e1681 = phi_16053_;
                                                    let _e1683 = function_2(select(_e1677, 1.85f, _e1681));
                                                    let _e1685 = (_e1637 * _e1527.w);
                                                    let _e1693 = ((1f - _e1055.w) * (1f - exp2((-1.442695f * ((((_e1641 * _e1527.x) * _e1633) * (1f + (0.55f * _e1635))) / (1f + (_e1587 * _e1587)))))));
                                                    phi_3682_ = (_e1055 + vec4<f32>(((_e1683.x * _e1685) * _e1693), ((_e1683.y * _e1685) * _e1693), ((_e1683.z * _e1685) * _e1693), _e1693));
                                                }
                                                let _e1700 = phi_3682_;
                                                phi_3683_ = _e1700;
                                                phi_3684_ = _e1344;
                                            }
                                            let _e1702 = phi_3683_;
                                            let _e1704 = phi_3684_;
                                            phi_3685_ = _e1702;
                                            phi_3686_ = _e1704;
                                        }
                                        let _e1706 = phi_3685_;
                                        let _e1708 = phi_3686_;
                                        phi_3690_ = _e1706;
                                        phi_3691_ = _e1708;
                                    }
                                    let _e1710 = phi_3690_;
                                    let _e1712 = phi_3691_;
                                    phi_3692_ = _e1710;
                                    phi_3693_ = _e1281;
                                    phi_3694_ = _e1712;
                                }
                                let _e1714 = phi_3692_;
                                let _e1716 = phi_3693_;
                                let _e1718 = phi_3694_;
                                phi_3695_ = _e1714;
                                phi_3696_ = _e1716;
                                phi_3697_ = _e1718;
                            }
                            let _e1720 = phi_3695_;
                            let _e1722 = phi_3696_;
                            let _e1724 = phi_3697_;
                            phi_3706_ = select(_e1720, _e1055, vec4(select(_e1724, true, _e1722)));
                        } else {
                            phi_3706_ = _e1055;
                        }
                        let _e1729 = phi_3706_;
                        if _e1063 {
                            phi_3716_ = _e636;
                        } else {
                            phi_3716_ = vec2<f32>((_e636.x + _e1258), (_e636.y + _e1259));
                        }
                        let _e1736 = phi_3716_;
                        phi_3717_ = _e1736;
                        phi_3718_ = _e1729;
                    } else {
                        phi_3717_ = _e636;
                        phi_3718_ = _e1055;
                    }
                    let _e1738 = phi_3717_;
                    let _e1740 = phi_3718_;
                    if _e1060 {
                        phi_3743_ = vec4<f32>();
                        phi_3744_ = u32();
                        phi_3745_ = false;
                        phi_3746_ = false;
                    } else {
                        let _e1741 = (_e817 <= 0f);
                        if _e1741 {
                            phi_3740_ = vec4<f32>();
                            phi_3741_ = u32();
                        } else {
                            phi_3740_ = vec4<f32>((_e638.x + _e809), (_e638.y + _e810), (_e638.z + _e811), (_e638.w + _e812));
                            phi_3741_ = (_e640 + 1u);
                        }
                        let _e1749 = phi_3740_;
                        let _e1751 = phi_3741_;
                        phi_3743_ = _e1749;
                        phi_3744_ = _e1751;
                        phi_3745_ = !(_e1741);
                        phi_3746_ = _e1741;
                    }
                    let _e1754 = phi_3743_;
                    let _e1756 = phi_3744_;
                    let _e1758 = phi_3745_;
                    let _e1760 = phi_3746_;
                    phi_3747_ = _e1740;
                    phi_3748_ = _e1738;
                    phi_3751_ = _e1754;
                    phi_3752_ = _e1756;
                    phi_3754_ = _e1758;
                    phi_3755_ = _e1060;
                    phi_3756_ = _e1760;
                } else {
                    phi_3747_ = vec4<f32>();
                    phi_3748_ = vec2<f32>();
                    phi_3751_ = vec4<f32>();
                    phi_3752_ = u32();
                    phi_3754_ = false;
                    phi_3755_ = false;
                    phi_3756_ = false;
                }
                let _e1762 = phi_3747_;
                let _e1764 = phi_3748_;
                let _e1766 = phi_3751_;
                let _e1768 = phi_3752_;
                let _e1770 = phi_3754_;
                let _e1772 = phi_3755_;
                let _e1774 = phi_3756_;
                phi_3758_ = _e1762;
                phi_3759_ = _e720;
                phi_3760_ = _e722;
                phi_3761_ = _e724;
                phi_3762_ = _e726;
                phi_3763_ = _e728;
                phi_3764_ = _e817;
                phi_3765_ = _e829;
                phi_3766_ = _e830;
                phi_3767_ = _e831;
                phi_3768_ = _e832;
                phi_3769_ = _e837;
                phi_3770_ = _e838;
                phi_3771_ = _e839;
                phi_3772_ = _e840;
                phi_3773_ = _e1764;
                phi_3776_ = _e1766;
                phi_3777_ = _e1768;
                phi_3779_ = _e820;
                phi_3780_ = _e1057;
                phi_3781_ = _e1770;
                phi_3782_ = _e1772;
                phi_3783_ = _e1774;
                phi_3784_ = !(_e1059);
            } else {
                phi_3758_ = vec4<f32>();
                phi_3759_ = f32();
                phi_3760_ = f32();
                phi_3761_ = f32();
                phi_3762_ = f32();
                phi_3763_ = f32();
                phi_3764_ = f32();
                phi_3765_ = f32();
                phi_3766_ = f32();
                phi_3767_ = f32();
                phi_3768_ = f32();
                phi_3769_ = f32();
                phi_3770_ = f32();
                phi_3771_ = f32();
                phi_3772_ = f32();
                phi_3773_ = vec2<f32>();
                phi_3776_ = vec4<f32>();
                phi_3777_ = u32();
                phi_3779_ = vec4<f32>();
                phi_3780_ = vec4<f32>();
                phi_3781_ = false;
                phi_3782_ = false;
                phi_3783_ = false;
                phi_3784_ = false;
            }
            let _e1777 = phi_3758_;
            let _e1779 = phi_3759_;
            let _e1781 = phi_3760_;
            let _e1783 = phi_3761_;
            let _e1785 = phi_3762_;
            let _e1787 = phi_3763_;
            let _e1789 = phi_3764_;
            let _e1791 = phi_3765_;
            let _e1793 = phi_3766_;
            let _e1795 = phi_3767_;
            let _e1797 = phi_3768_;
            let _e1799 = phi_3769_;
            let _e1801 = phi_3770_;
            let _e1803 = phi_3771_;
            let _e1805 = phi_3772_;
            let _e1807 = phi_3773_;
            let _e1809 = phi_3776_;
            let _e1811 = phi_3777_;
            let _e1813 = phi_3779_;
            let _e1815 = phi_3780_;
            let _e1817 = phi_3781_;
            let _e1819 = phi_3782_;
            let _e1821 = phi_3783_;
            let _e1823 = phi_3784_;
            phi_3786_ = _e1777;
            phi_3787_ = _e1779;
            phi_3788_ = _e1781;
            phi_3789_ = _e1783;
            phi_3790_ = _e1785;
            phi_3791_ = _e1787;
            phi_3792_ = _e1789;
            phi_3793_ = _e1791;
            phi_3794_ = _e1793;
            phi_3795_ = _e1795;
            phi_3796_ = _e1797;
            phi_3797_ = _e1799;
            phi_3798_ = _e1801;
            phi_3799_ = _e1803;
            phi_3800_ = _e1805;
            phi_3801_ = _e1807;
            phi_2424_ = _e1809;
            phi_2426_ = _e1811;
            phi_2430_ = _e1813;
            phi_3803_ = _e1815;
            phi_3804_ = _e1817;
            phi_3805_ = _e1819;
            phi_3806_ = _e1821;
            phi_3808_ = _e1823;
            phi_3809_ = !(_e674);
        } else {
            phi_3786_ = vec4<f32>();
            phi_3787_ = f32();
            phi_3788_ = f32();
            phi_3789_ = f32();
            phi_3790_ = f32();
            phi_3791_ = f32();
            phi_3792_ = f32();
            phi_3793_ = f32();
            phi_3794_ = f32();
            phi_3795_ = f32();
            phi_3796_ = f32();
            phi_3797_ = f32();
            phi_3798_ = f32();
            phi_3799_ = f32();
            phi_3800_ = f32();
            phi_3801_ = vec2<f32>();
            phi_2424_ = vec4<f32>();
            phi_2426_ = u32();
            phi_2430_ = vec4<f32>();
            phi_3803_ = vec4<f32>();
            phi_3804_ = false;
            phi_3805_ = false;
            phi_3806_ = false;
            phi_3808_ = false;
            phi_3809_ = false;
        }
        let _e1826 = phi_3786_;
        let _e1828 = phi_3787_;
        let _e1830 = phi_3788_;
        let _e1832 = phi_3789_;
        let _e1834 = phi_3790_;
        let _e1836 = phi_3791_;
        let _e1838 = phi_3792_;
        let _e1840 = phi_3793_;
        let _e1842 = phi_3794_;
        let _e1844 = phi_3795_;
        let _e1846 = phi_3796_;
        let _e1848 = phi_3797_;
        let _e1850 = phi_3798_;
        let _e1852 = phi_3799_;
        let _e1854 = phi_3800_;
        let _e1856 = phi_3801_;
        let _e1858 = phi_2424_;
        let _e1860 = phi_2426_;
        let _e1862 = phi_2430_;
        let _e1864 = phi_3803_;
        let _e1866 = phi_3804_;
        let _e1868 = phi_3805_;
        let _e1870 = phi_3806_;
        let _e1872 = phi_3808_;
        let _e1874 = phi_3809_;
        local = _e1868;
        local_1 = _e1826;
        local_2 = _e1868;
        local_3 = _e1870;
        local_4 = _e1868;
        local_5 = !(_e645);
        local_6 = _e1868;
        local_7 = _e1872;
        local_8 = _e1868;
        local_9 = _e1874;
        local_11 = _e1838;
        local_12 = _e1848;
        local_13 = _e1840;
        local_14 = _e1830;
        local_15 = _e1840;
        local_16 = _e1848;
        local_17 = _e1830;
        local_18 = _e1850;
        local_19 = _e1852;
        local_20 = _e1854;
        local_21 = _e1842;
        local_22 = _e1844;
        local_23 = _e1846;
        local_24 = _e1832;
        local_25 = _e1834;
        local_26 = _e1836;
        local_30 = _e1856;
        local_31 = _e1848;
        local_32 = _e1840;
        local_33 = _e1830;
        local_34 = _e1848;
        local_35 = _e1840;
        local_36 = _e1830;
        local_37 = _e1848;
        local_38 = _e1840;
        local_39 = _e1830;
        local_40 = _e1828;
        local_41 = _e1826;
        local_42 = _e1868;
        local_45 = _e1864;
        continue;
        continuing {
            phi_2420_ = _e1856;
            phi_2423_ = _e1858;
            phi_2425_ = _e1860;
            phi_2427_ = _e1826;
            phi_2429_ = _e1862;
            break if !(_e1866);
        }
    }
    let _e1878 = local;
    if _e1878 {
        let _e1880 = local_1;
        phi_3814_ = type_16(_e1880, vec4<f32>(0f, 0f, 0f, -1f));
    } else {
        phi_3814_ = type_16();
    }
    let _e1883 = phi_3814_;
    let _e1885 = local_2;
    let _e1887 = local_3;
    let _e1888 = select(_e1887, false, _e1885);
    let _e1890 = local_4;
    let _e1892 = local_5;
    let _e1895 = local_6;
    let _e1897 = local_7;
    let _e1900 = local_8;
    let _e1902 = local_9;
    if _e1888 {
        let _e1905 = local_10;
        let _e1908 = local_11;
        let _e1910 = (_e1905.x / (_e1905.x - _e1908));
        let _e1912 = local_12;
        let _e1915 = local_13;
        let _e1919 = local_14;
        let _e1924 = local_15;
        let _e1928 = local_16;
        let _e1933 = local_17;
        let _e1936 = (_e1910 - ((_e1905.x + (_e1910 * (_e1919 + (_e1910 * (_e1915 + (_e1910 * _e1912)))))) / (_e1933 + (_e1910 * ((2f * _e1924) + ((3f * _e1910) * _e1928))))));
        let _e1938 = select(_e1936, 0f, (_e1936 < 0f));
        let _e1940 = select(_e1938, 1f, (_e1938 > 1f));
        let _e1942 = local_18;
        let _e1945 = local_19;
        let _e1948 = local_20;
        let _e1951 = local_21;
        let _e1954 = local_22;
        let _e1957 = local_23;
        let _e1963 = local_24;
        let _e1966 = local_25;
        let _e1969 = local_26;
        let _e1975 = local_27;
        let _e1977 = (_e1975.y + ((_e1963 + ((_e1951 + (_e1942 * _e1940)) * _e1940)) * _e1940));
        let _e1979 = local_28;
        let _e1981 = (_e1979.z + ((_e1966 + ((_e1954 + (_e1945 * _e1940)) * _e1940)) * _e1940));
        let _e1983 = local_29;
        let _e1985 = (_e1983.w + ((_e1969 + ((_e1957 + (_e1948 * _e1940)) * _e1940)) * _e1940));
        let _e1989 = global_1.member.member_1[3u];
        let _e1991 = local_30;
        let _e1994 = (0.11270166f * _e1940);
        let _e1996 = local_31;
        let _e1999 = local_32;
        let _e2003 = local_33;
        let _e2006 = (_e1905.x + ((_e2003 + ((_e1999 + (_e1996 * _e1994)) * _e1994)) * _e1994));
        let _e2012 = (2f * _e553);
        let _e2013 = (_e421 * _e542);
        let _e2018 = (0.5f * _e1940);
        let _e2020 = local_34;
        let _e2023 = local_35;
        let _e2027 = local_36;
        let _e2030 = (_e1905.x + ((_e2027 + ((_e2023 + (_e2020 * _e2018)) * _e2018)) * _e2018));
        let _e2041 = (0.88729835f * _e1940);
        let _e2043 = local_37;
        let _e2046 = local_38;
        let _e2050 = local_39;
        let _e2053 = (_e1905.x + ((_e2050 + ((_e2046 + (_e2043 * _e2041)) * _e2041)) * _e2041));
        let _e2069 = local_40;
        let _e2073 = ((_e1989 - _e1991.x) - ((((_e421 * (((_e2006 * (_e2012 - (_e2013 * _e2006))) / ((1f - (_e443 * _e2006)) * (1f - (_e444 * _e2006)))) + ((_e2053 * (_e2012 - (_e2013 * _e2053))) / ((1f - (_e443 * _e2053)) * (1f - (_e444 * _e2053)))))) * 5f) + ((_e421 * ((_e2030 * (_e2012 - (_e2013 * _e2030))) / ((1f - (_e443 * _e2030)) * (1f - (_e444 * _e2030))))) * 8f)) * ((_e2069 * _e1940) * 0.055555556f)));
        let _e2074 = cos(_e2073);
        let _e2075 = sin(_e2073);
        let _e2082 = (1f / sqrt((((_e1977 * _e1977) + (_e1981 * _e1981)) + (_e1985 * _e1985))));
        let _e2094 = local_41;
        phi_3969_ = type_16(_e2094, vec4<f32>((((_e2074 * _e1977) - (_e2075 * _e1981)) * _e2082), (((_e2075 * _e1977) + (_e2074 * _e1981)) * _e2082), (_e1985 * _e2082), 0f));
    } else {
        phi_3969_ = _e1883;
    }
    let _e2097 = phi_3969_;
    let _e2099 = local_42;
    let _e2100 = select(_e2099, true, _e1888);
    let _e2104 = select(select(select(_e1892, false, _e1890), false, _e1888), false, _e2100);
    if _e2104 {
        let _e2108 = local_43;
        phi_3985_ = type_16(_e2108, vec4<f32>(0f, 0f, 0f, -2f));
    } else {
        phi_3985_ = type_16();
    }
    let _e2111 = phi_3985_;
    let _e2112 = select(select(select(select(_e1897, false, _e1895), false, _e1888), false, _e2100), false, _e2104);
    if _e2112 {
        let _e2116 = local_44;
        let _e2118 = local_45;
        phi_3993_ = type_16(_e2116, _e2118);
    } else {
        phi_3993_ = _e2097;
    }
    let _e2121 = phi_3993_;
    let _e2122 = select(select(_e2100, false, _e2104), true, _e2112);
    let _e2124 = select(select(select(select(select(select(_e1902, false, _e1900), false, _e1888), false, _e2100), false, _e2104), false, _e2112), false, _e2122);
    if _e2124 {
        let _e2126 = local_46;
        phi_4004_ = type_16(_e2126, vec4<f32>(0f, 0f, 0f, -1f));
    } else {
        phi_4004_ = _e2121;
    }
    let _e2129 = phi_4004_;
    if select(_e2122, true, _e2124) {
        phi_4009_ = _e2129;
    } else {
        phi_4009_ = _e2111;
    }
    let _e2132 = phi_4009_;
    global_7 = _e2132.member;
    global_8 = _e2132.member_1;
    return;
}

fn function_8(param_26: f32, param_27: f32, param_28: f32, param_29: f32, param_30: f32) -> vec2<f32> {
    let _e399 = ((param_27 - (param_29 * 0.15915494f)) + (0.105f * param_26));
    let _e403 = (param_30 * (1f + (0.14f * abs(param_29))));
    let _e406 = function_3((param_26 + (0.023f * param_28)), _e399, 5.3f, 12f, _e403);
    let _e410 = ((_e399 + (0.014f * _e406)) + (0.008f * param_28));
    let _e413 = function_3((param_26 + (0.072f * _e406)), _e410, 13.8f, 26f, _e403);
    let _e424 = function_3((((param_26 + (0.09f * _e406)) + (0.036f * _e413)) + (param_28 * (0.012f + (0.021f * _e406)))), (_e410 + (0.008f * _e413)), 33.5f, 45f, _e403);
    return vec2<f32>((((1.28f * _e406) + (0.93f * _e413)) + (0.67f * _e424)), ((0.71f * _e413) + (1.24f * _e424)));
}

fn function_9() {
    var phi_16068_: bool;
    var phi_4281_: u32;
    var phi_4282_: f32;
    var phi_4283_: f32;
    var phi_4316_: bool;
    var phi_4328_: bool;
    var phi_4330_: vec2<f32>;
    var phi_4333_: vec4<f32>;
    var phi_4335_: u32;
    var phi_4337_: vec4<f32>;
    var phi_4339_: vec4<f32>;
    var phi_4387_: bool;
    var phi_4388_: bool;
    var phi_4389_: bool;
    var phi_4405_: bool;
    var phi_4406_: bool;
    var phi_16083_: bool;
    var phi_4430_: bool;
    var phi_16098_: bool;
    var phi_4436_: f32;
    var phi_4437_: f32;
    var phi_16113_: bool;
    var phi_16128_: bool;
    var phi_4602_: bool;
    var phi_4615_: bool;
    var phi_4616_: bool;
    var phi_16143_: bool;
    var phi_4835_: vec4<f32>;
    var phi_4836_: vec4<f32>;
    var phi_4837_: bool;
    var phi_4838_: vec4<f32>;
    var phi_4839_: vec4<f32>;
    var phi_4840_: bool;
    var phi_4844_: vec4<f32>;
    var phi_4845_: vec4<f32>;
    var phi_4846_: bool;
    var phi_4847_: vec4<f32>;
    var phi_4848_: vec4<f32>;
    var phi_4849_: bool;
    var phi_4858_: bool;
    var phi_16158_: bool;
    var phi_16173_: bool;
    var phi_4876_: bool;
    var phi_4878_: bool;
    var phi_4879_: bool;
    var phi_4880_: bool;
    var phi_4881_: bool;
    var phi_4902_: bool;
    var phi_4903_: bool;
    var phi_4904_: bool;
    var phi_4905_: bool;
    var phi_4972_: vec4<f32>;
    var phi_4973_: f32;
    var phi_16188_: bool;
    var phi_16203_: bool;
    var phi_16218_: bool;
    var phi_16233_: bool;
    var phi_16248_: bool;
    var phi_16263_: bool;
    var phi_16278_: bool;
    var phi_16293_: bool;
    var phi_16308_: bool;
    var phi_5192_: vec2<f32>;
    var phi_16323_: bool;
    var phi_16338_: bool;
    var phi_16353_: bool;
    var phi_16368_: bool;
    var phi_5211_: vec2<f32>;
    var phi_16383_: bool;
    var phi_16398_: bool;
    var phi_16428_: bool;
    var phi_5461_: vec4<f32>;
    var phi_5462_: vec4<f32>;
    var phi_16413_: bool;
    var phi_5361_: vec4<f32>;
    var phi_5463_: vec4<f32>;
    var phi_16443_: bool;
    var phi_16458_: bool;
    var phi_16473_: bool;
    var phi_16488_: bool;
    var phi_16503_: bool;
    var phi_16518_: bool;
    var phi_5502_: vec2<f32>;
    var phi_16539_: bool;
    var phi_16560_: bool;
    var phi_5757_: vec2<f32>;
    var phi_5780_: vec2<f32>;
    var phi_16602_: bool;
    var phi_16617_: bool;
    var phi_5852_: bool;
    var phi_5865_: bool;
    var phi_5892_: vec4<f32>;
    var phi_5894_: vec4<f32>;
    var phi_5895_: bool;
    var phi_16632_: bool;
    var phi_16656_: bool;
    var phi_16671_: bool;
    var phi_16690_: bool;
    var phi_16705_: bool;
    var phi_6111_: f32;
    var phi_6129_: f32;
    var phi_16738_: bool;
    var phi_16753_: bool;
    var phi_6195_: vec4<f32>;
    var phi_6196_: vec4<f32>;
    var phi_6222_: vec4<f32>;
    var phi_6223_: vec4<f32>;
    var phi_6224_: vec4<f32>;
    var phi_6225_: bool;
    var phi_6226_: vec4<f32>;
    var phi_6227_: bool;
    var phi_6228_: bool;
    var phi_6236_: vec4<f32>;
    var phi_6237_: bool;
    var phi_6241_: vec4<f32>;
    var phi_6242_: bool;
    var phi_6243_: vec4<f32>;
    var phi_6244_: bool;
    var phi_6245_: bool;
    var phi_6253_: vec4<f32>;
    var phi_6254_: bool;
    var phi_6258_: vec4<f32>;
    var phi_6259_: bool;
    var phi_6260_: vec4<f32>;
    var phi_6261_: bool;
    var phi_6262_: bool;
    var phi_6263_: vec4<f32>;
    var phi_6264_: bool;
    var phi_6265_: bool;
    var phi_6266_: vec4<f32>;
    var phi_6267_: bool;
    var phi_6268_: bool;
    var phi_6269_: vec4<f32>;
    var phi_6270_: bool;
    var phi_6271_: bool;
    var phi_6272_: vec4<f32>;
    var phi_6273_: bool;
    var phi_6274_: bool;
    var phi_6283_: vec4<f32>;
    var phi_6293_: vec2<f32>;
    var phi_6294_: vec2<f32>;
    var phi_6295_: vec4<f32>;
    var phi_6317_: vec4<f32>;
    var phi_6318_: u32;
    var phi_6320_: vec4<f32>;
    var phi_6321_: u32;
    var phi_6322_: bool;
    var phi_6323_: bool;
    var phi_6324_: vec4<f32>;
    var phi_6325_: vec2<f32>;
    var phi_6328_: vec4<f32>;
    var phi_6329_: u32;
    var phi_6331_: bool;
    var phi_6332_: bool;
    var phi_6333_: bool;
    var phi_6335_: vec4<f32>;
    var phi_6336_: f32;
    var phi_6337_: f32;
    var phi_6338_: f32;
    var phi_6339_: f32;
    var phi_6340_: f32;
    var phi_6341_: f32;
    var phi_6342_: f32;
    var phi_6343_: f32;
    var phi_6344_: f32;
    var phi_6345_: f32;
    var phi_6346_: f32;
    var phi_6347_: f32;
    var phi_6348_: f32;
    var phi_6349_: f32;
    var phi_6350_: vec2<f32>;
    var phi_6353_: vec4<f32>;
    var phi_6354_: u32;
    var phi_6356_: vec4<f32>;
    var phi_6357_: vec4<f32>;
    var phi_6358_: bool;
    var phi_6359_: bool;
    var phi_6360_: bool;
    var phi_6361_: bool;
    var phi_6363_: vec4<f32>;
    var phi_6364_: f32;
    var phi_6365_: f32;
    var phi_6366_: f32;
    var phi_6367_: f32;
    var phi_6368_: f32;
    var phi_6369_: f32;
    var phi_6370_: f32;
    var phi_6371_: f32;
    var phi_6372_: f32;
    var phi_6373_: f32;
    var phi_6374_: f32;
    var phi_6375_: f32;
    var phi_6376_: f32;
    var phi_6377_: f32;
    var phi_6378_: vec2<f32>;
    var phi_4334_: vec4<f32>;
    var phi_4336_: u32;
    var phi_4340_: vec4<f32>;
    var phi_6380_: vec4<f32>;
    var phi_6381_: bool;
    var phi_6382_: bool;
    var phi_6383_: bool;
    var phi_6385_: bool;
    var phi_6386_: bool;
    var phi_25822_: bool;
    var phi_12364_: bool;
    var phi_12363_: bool;
    var phi_12362_: bool;
    var phi_12361_: bool;
    var phi_12360_: bool;
    var phi_12359_: vec4<f32>;
    var phi_12358_: vec4<f32>;
    var phi_12357_: vec2<f32>;
    var phi_12356_: f32;
    var phi_12355_: f32;
    var phi_12354_: f32;
    var phi_12353_: f32;
    var phi_12352_: f32;
    var phi_12351_: f32;
    var phi_12350_: f32;
    var phi_12349_: f32;
    var phi_12348_: f32;
    var phi_12347_: f32;
    var phi_12346_: f32;
    var phi_12345_: f32;
    var phi_12344_: f32;
    var phi_12343_: f32;
    var phi_6391_: type_16;
    var local_47: vec4<f32>;
    var local_48: vec4<f32>;
    var local_49: vec4<f32>;
    var local_50: vec4<f32>;
    var phi_6546_: type_16;
    var local_51: vec4<f32>;
    var phi_6562_: type_16;
    var local_52: vec4<f32>;
    var phi_6570_: type_16;
    var local_53: vec4<f32>;
    var phi_6581_: type_16;
    var phi_6586_: type_16;

    switch bitcast<i32>(0u) {
        default: {
            let _e392 = global;
            let _e397 = global_1.member.member_4[2u];
            let _e403 = global_1.member.member_4[3u];
            let _e409 = global_1.member.member[0u];
            let _e414 = global_1.member.member[1u];
            let _e417 = (((2f * (_e392.x + _e397)) - _e409) / _e414);
            let _e418 = ((_e414 - (2f * (_e392.y + _e403))) / _e414);
            let _e422 = global_1.member.member_1[0u];
            let _e426 = global_1.member.member_1[1u];
            let _e430 = global_1.member.member_1[2u];
            let _e431 = sin(_e430);
            let _e432 = cos(_e430);
            let _e435 = select(_e432, 0f, (abs(_e432) < 0.0000001f));
            let _e436 = (_e422 * _e422);
            let _e437 = (1f - _e436);
            if (_e437 != _e437) {
                phi_16068_ = true;
            } else {
                phi_16068_ = (0f >= _e437);
            }
            let _e441 = phi_16068_;
            let _e443 = sqrt(select(_e437, 0f, _e441));
            let _e444 = (1f + _e443);
            let _e445 = (1f - _e443);
            let _e448 = ((_e426 - _e444) * (_e426 - _e445));
            let _e449 = (_e426 * _e426);
            let _e452 = (_e449 + ((_e436 * _e435) * _e435));
            let _e453 = (_e449 + _e436);
            let _e458 = ((_e453 * _e453) - (((_e436 * _e448) * _e431) * _e431));
            let _e462 = global_1.member.member_5[0u];
            let _e467 = global_1.member.member_5[1u];
            let _e473 = global_1.member.member[2u];
            let _e474 = (((_e417 * _e462) - (_e418 * _e467)) * _e473);
            let _e478 = (((_e417 * _e467) + (_e418 * _e462)) * _e473);
            let _e484 = (1f / sqrt(((1f + (_e474 * _e474)) + (_e478 * _e478))));
            let _e488 = global_1.member.member_2[1u];
            let _e489 = cos(_e488);
            let _e490 = sin(_e488);
            let _e494 = global_1.member.member_2[0u];
            let _e495 = cos(_e494);
            let _e496 = sin(_e494);
            let _e498 = (_e489 - (_e478 * _e490));
            let _e502 = (((_e474 * _e496) - (_e498 * _e495)) * _e484);
            let _e510 = (((_e474 * _e495) + (_e498 * _e496)) * _e484);
            let _e514 = global_1.member.member_2[2u];
            let _e518 = global_1.member.member_2[3u];
            let _e524 = (1f / sqrt(((1f - (_e514 * _e514)) - (_e518 * _e518))));
            let _e527 = ((_e518 * _e502) + (_e514 * _e510));
            let _e532 = (_e524 * (1f - ((_e524 * _e527) / (_e524 + 1f))));
            let _e537 = (-((-((_e490 + (_e478 * _e489))) * _e484)) * sqrt(_e452));
            let _e542 = (((_e532 * _e514) - _e510) * sqrt((_e458 / _e452)));
            let _e543 = (_e431 * _e542);
            let _e544 = (_e448 * _e452);
            let _e550 = (2f * _e422);
            let _e554 = (((sqrt((_e544 / _e458)) * _e524) * (1f - _e527)) + (((_e550 * _e426) * _e543) / _e458));
            let _e555 = (_e422 * _e554);
            let _e556 = (_e537 * _e537);
            let _e559 = (_e555 * _e555);
            let _e562 = (_e556 + ((_e435 * _e435) * ((_e542 * _e542) - _e559)));
            let _e564 = (_e542 - (_e555 * _e431));
            let _e566 = (_e562 + (_e543 * _e543));
            let _e569 = (3f * (_e556 + (_e564 * _e564)));
            let _e571 = ((2f * _e436) * _e562);
            let _e585 = global_1.member.member_4[1u];
            if (_e585 < 0.5f) {
                phi_4281_ = 96u;
                phi_4282_ = 0.48f;
                phi_4283_ = 0.3f;
            } else {
                let _e587 = (_e585 < 1.5f);
                phi_4281_ = select(320u, 160u, _e587);
                phi_4282_ = select(0.17f, 0.32f, _e587);
                phi_4283_ = select(0.1f, 0.19f, _e587);
            }
            let _e592 = phi_4281_;
            let _e594 = phi_4282_;
            let _e596 = phi_4283_;
            let _e597 = (2f * _e559);
            let _e602 = (_e596 / sqrt(((_e566 + _e597) + (_e554 * _e554))));
            let _e603 = (1f / _e444);
            let _e607 = global_1.member.member_3[0u];
            let _e608 = (1f / _e607);
            let _e612 = global_1.member.member_3[1u];
            let _e613 = (1f / _e612);
            let _e614 = (_e559 - _e566);
            let _e619 = (_e603 * (_e614 + (_e603 * (_e569 - (_e571 * _e603)))));
            let _e623 = global_1.member.member_3[3u];
            if (_e623 > 0.5f) {
                phi_4316_ = (_e623 < 2.5f);
            } else {
                phi_4316_ = false;
            }
            let _e627 = phi_4316_;
            if (_e623 > 2.5f) {
                let _e632 = global_1.member.member_5[2u];
                phi_4328_ = (_e632 > 0f);
            } else {
                phi_4328_ = false;
            }
            let _e635 = phi_4328_;
            phi_4330_ = vec2<f32>(0f, 0f);
            phi_4333_ = vec4<f32>(((((_e532 * _e518) - _e502) * sqrt(_e544)) / _e449), (-(_e435) * _e537), -(_e542), (_e431 * _e537));
            phi_4335_ = 0u;
            phi_4337_ = vec4<f32>(0f, 0f, 0f, 0f);
            phi_4339_ = vec4<f32>((1f / _e426), _e431, 0f, _e435);
            loop {
                let _e637 = phi_4330_;
                let _e639 = phi_4333_;
                let _e641 = phi_4335_;
                let _e643 = phi_4337_;
                let _e645 = phi_4339_;
                local_47 = _e645;
                local_48 = _e645;
                local_49 = _e645;
                local_50 = _e645;
                local_51 = _e643;
                local_52 = _e643;
                local_53 = _e643;
                let _e646 = (_e641 < _e592);
                if _e646 {
                    let _e647 = -(_e566);
                    let _e651 = (_e647 - ((_e597 * _e645.w) * _e645.w));
                    let _e657 = (_e645.x * (_e614 + (_e645.x * (_e569 - (_e571 * _e645.x)))));
                    let _e659 = (_e651 * _e645.y);
                    let _e661 = (_e651 * _e645.z);
                    let _e663 = ((_e651 + _e559) * _e645.w);
                    if (_e645.x >= _e608) {
                        if (_e639.x >= 0f) {
                            if (_e657 >= 0f) {
                                phi_4387_ = (_e619 < 0f);
                            } else {
                                phi_4387_ = true;
                            }
                            let _e671 = phi_4387_;
                            phi_4388_ = _e671;
                        } else {
                            phi_4388_ = true;
                        }
                        let _e673 = phi_4388_;
                        phi_4389_ = _e673;
                    } else {
                        phi_4389_ = true;
                    }
                    let _e675 = phi_4389_;
                    if _e675 {
                        if _e627 {
                            if (_e643.x == 0f) {
                                phi_4405_ = true;
                            } else {
                                phi_4405_ = (_e623 > 1.5f);
                            }
                            let _e680 = phi_4405_;
                            phi_4406_ = _e680;
                        } else {
                            phi_4406_ = false;
                        }
                        let _e682 = phi_4406_;
                        let _e683 = (_e603 - _e645.x);
                        if (_e683 != _e683) {
                            phi_16083_ = true;
                        } else {
                            phi_16083_ = (0.000005f >= _e683);
                        }
                        let _e687 = phi_16083_;
                        let _e688 = select(_e683, 0.000005f, _e687);
                        if select(_e635, true, _e682) {
                            if (_e645.x >= _e613) {
                                phi_4430_ = true;
                            } else {
                                phi_4430_ = (_e639.x > 0f);
                            }
                            let _e694 = phi_4430_;
                            if _e694 {
                                if (_e688 != _e688) {
                                    phi_16098_ = true;
                                } else {
                                    phi_16098_ = (_e645.x <= _e688);
                                }
                                let _e698 = phi_16098_;
                                phi_4436_ = select(_e688, _e645.x, _e698);
                            } else {
                                phi_4436_ = _e688;
                            }
                            let _e701 = phi_4436_;
                            phi_4437_ = _e701;
                        } else {
                            phi_4437_ = _e688;
                        }
                        let _e703 = phi_4437_;
                        let _e709 = (abs(_e639.x) + ((0.5f * _e602) * abs(_e657)));
                        if (_e709 != _e709) {
                            phi_16113_ = true;
                        } else {
                            phi_16113_ = (0.000000000001f >= _e709);
                        }
                        let _e714 = phi_16113_;
                        let _e716 = ((_e594 * _e703) / select(_e709, 0.000000000001f, _e714));
                        if (_e602 != _e602) {
                            phi_16128_ = true;
                        } else {
                            phi_16128_ = (_e716 <= _e602);
                        }
                        let _e720 = phi_16128_;
                        let _e721 = select(_e602, _e716, _e720);
                        let _e722 = (_e721 * _e721);
                        let _e723 = (_e639.x * _e721);
                        let _e725 = (_e639.y * _e721);
                        let _e727 = (_e639.z * _e721);
                        let _e729 = (_e639.w * _e721);
                        let _e738 = (0.125f * _e722);
                        let _e743 = ((_e645.x + (_e723 * 0.5f)) + (_e657 * _e738));
                        let _e746 = ((_e645.w + (_e729 * 0.5f)) + (_e663 * _e738));
                        let _e749 = (_e647 - ((_e597 * _e746) * _e746));
                        let _e754 = (_e743 * (_e614 + (_e743 * (_e569 - (_e571 * _e743)))));
                        let _e755 = (_e749 * ((_e645.y + (_e725 * 0.5f)) + (_e659 * _e738)));
                        let _e756 = (_e749 * ((_e645.z + (_e727 * 0.5f)) + (_e661 * _e738)));
                        let _e758 = ((_e749 + _e559) * _e746);
                        let _e763 = (0.5f * _e722);
                        let _e768 = ((_e645.x + _e723) + (_e754 * _e763));
                        let _e771 = ((_e645.w + _e729) + (_e758 * _e763));
                        let _e774 = (_e647 - ((_e597 * _e771) * _e771));
                        let _e792 = (_e722 * 0.16666667f);
                        let _e793 = ((_e657 + (_e754 * 2f)) * _e792);
                        let _e794 = ((_e659 + (_e755 * 2f)) * _e792);
                        let _e795 = ((_e661 + (_e756 * 2f)) * _e792);
                        let _e796 = ((_e663 + (_e758 * 2f)) * _e792);
                        let _e809 = (_e721 * 0.16666667f);
                        let _e810 = (((_e657 + (_e754 * 4f)) + (_e768 * (_e614 + (_e768 * (_e569 - (_e571 * _e768)))))) * _e809);
                        let _e811 = (((_e659 + (_e755 * 4f)) + (_e774 * ((_e645.y + _e725) + (_e755 * _e763)))) * _e809);
                        let _e812 = (((_e661 + (_e756 * 4f)) + (_e774 * ((_e645.z + _e727) + (_e756 * _e763)))) * _e809);
                        let _e813 = (((_e663 + (_e758 * 4f)) + ((_e774 + _e559) * _e771)) * _e809);
                        let _e814 = (_e723 + _e793);
                        let _e817 = (_e729 + _e796);
                        let _e818 = (_e645.x + _e814);
                        let _e819 = (_e645.w + _e817);
                        let _e821 = (_e645 + vec4<f32>(_e814, (_e725 + _e794), (_e727 + _e795), _e817));
                        let _e826 = (_e810 * _e721);
                        let _e827 = (_e811 * _e721);
                        let _e828 = (_e812 * _e721);
                        let _e829 = (_e813 * _e721);
                        let _e830 = ((_e793 * 3f) - _e826);
                        let _e831 = ((_e794 * 3f) - _e827);
                        let _e832 = ((_e795 * 3f) - _e828);
                        let _e833 = ((_e796 * 3f) - _e829);
                        let _e838 = (_e826 - (_e793 * 2f));
                        let _e839 = (_e827 - (_e794 * 2f));
                        let _e840 = (_e828 - (_e795 * 2f));
                        let _e841 = (_e829 - (_e796 * 2f));
                        if _e682 {
                            if (_e645.w > 0f) {
                                phi_4602_ = (_e819 > 0f);
                            } else {
                                phi_4602_ = true;
                            }
                            let _e846 = phi_4602_;
                            if _e846 {
                                if (_e645.w < 0f) {
                                    phi_4615_ = (_e819 >= 0f);
                                } else {
                                    phi_4615_ = false;
                                }
                                let _e850 = phi_4615_;
                                phi_4616_ = _e850;
                            } else {
                                phi_4616_ = true;
                            }
                            let _e852 = phi_4616_;
                            if _e852 {
                                let _e854 = (_e645.w / (_e645.w - _e819));
                                let _e868 = (_e854 - ((_e645.w + (_e854 * (_e729 + (_e854 * (_e833 + (_e854 * _e841)))))) / (_e729 + (_e854 * ((2f * _e833) + ((3f * _e854) * _e841))))));
                                let _e870 = select(_e868, 0f, (_e868 < 0f));
                                let _e872 = select(_e870, 1f, (_e870 > 1f));
                                let _e888 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e872)) * _e872)) * _e872));
                                if (_e888 >= _e613) {
                                    if (_e888 <= _e608) {
                                        let _e895 = (0.11270166f * _e872);
                                        let _e906 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e895)) * _e895)) * _e895));
                                        let _e913 = (2f * _e554);
                                        let _e914 = (_e422 * _e543);
                                        let _e918 = ((_e906 * (_e913 - (_e914 * _e906))) / ((1f - (_e444 * _e906)) * (1f - (_e445 * _e906))));
                                        let _e919 = (_e422 * (_e645.w + ((_e729 + ((_e833 + (_e841 * _e895)) * _e895)) * _e895)));
                                        let _e929 = (0.5f * _e872);
                                        let _e940 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e929)) * _e929)) * _e929));
                                        let _e950 = ((_e940 * (_e913 - (_e914 * _e940))) / ((1f - (_e444 * _e940)) * (1f - (_e445 * _e940))));
                                        let _e951 = (_e422 * (_e645.w + ((_e729 + ((_e833 + (_e841 * _e929)) * _e929)) * _e929)));
                                        let _e962 = (0.88729835f * _e872);
                                        let _e973 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e962)) * _e962)) * _e962));
                                        let _e983 = ((_e973 * (_e913 - (_e914 * _e973))) / ((1f - (_e444 * _e973)) * (1f - (_e445 * _e973))));
                                        let _e984 = (_e422 * (_e645.w + ((_e729 + ((_e833 + (_e841 * _e962)) * _e962)) * _e962)));
                                        let _e1004 = ((_e721 * _e872) * 0.055555556f);
                                        let _e1012 = global_1.member.member_1[3u];
                                        let _e1017 = (_e888 * sqrt(_e888));
                                        let _e1021 = ((1f - (3f * _e888)) + (_e550 * _e1017));
                                        if (_e1021 != _e1021) {
                                            phi_16143_ = true;
                                        } else {
                                            phi_16143_ = (0f >= _e1021);
                                        }
                                        let _e1025 = phi_16143_;
                                        let _e1033 = vec4<f32>((1f / _e888), ((_e1012 + atan2((_e645.z + ((_e727 + ((_e832 + (_e840 * _e872)) * _e872)) * _e872)), (_e645.y + ((_e725 + ((_e831 + (_e839 * _e872)) * _e872)) * _e872)))) - (_e637.x + ((((_e422 * (_e918 + _e983)) * 5f) + ((_e422 * _e950) * 8f)) * _e1004))), (sqrt(select(_e1021, 0f, _e1025)) / (_e554 + ((_e555 - _e543) * _e1017))), (_e637.y + ((((((_e554 * ((1f / (_e906 * _e906)) + (_e919 * _e919))) + ((2f / _e906) * (_e554 + _e918))) + ((_e554 * ((1f / (_e973 * _e973)) + (_e984 * _e984))) + ((2f / _e973) * (_e554 + _e983)))) * 5f) + (((_e554 * ((1f / (_e940 * _e940)) + (_e951 * _e951))) + ((2f / _e940) * (_e554 + _e950))) * 8f)) * _e1004)));
                                        phi_4835_ = _e1033;
                                        phi_4836_ = _e1033;
                                        phi_4837_ = (_e643.x <= 0f);
                                    } else {
                                        phi_4835_ = vec4<f32>();
                                        phi_4836_ = _e643;
                                        phi_4837_ = true;
                                    }
                                    let _e1038 = phi_4835_;
                                    let _e1040 = phi_4836_;
                                    let _e1042 = phi_4837_;
                                    phi_4838_ = _e1038;
                                    phi_4839_ = _e1040;
                                    phi_4840_ = _e1042;
                                } else {
                                    phi_4838_ = vec4<f32>();
                                    phi_4839_ = _e643;
                                    phi_4840_ = true;
                                }
                                let _e1044 = phi_4838_;
                                let _e1046 = phi_4839_;
                                let _e1048 = phi_4840_;
                                phi_4844_ = _e1046;
                                phi_4845_ = _e1044;
                                phi_4846_ = _e1048;
                            } else {
                                phi_4844_ = _e643;
                                phi_4845_ = vec4<f32>();
                                phi_4846_ = true;
                            }
                            let _e1050 = phi_4844_;
                            let _e1052 = phi_4845_;
                            let _e1054 = phi_4846_;
                            phi_4847_ = _e1050;
                            phi_4848_ = _e1052;
                            phi_4849_ = _e1054;
                        } else {
                            phi_4847_ = _e643;
                            phi_4848_ = vec4<f32>();
                            phi_4849_ = true;
                        }
                        let _e1056 = phi_4847_;
                        let _e1058 = phi_4848_;
                        let _e1060 = phi_4849_;
                        if _e1060 {
                            let _e1061 = (_e818 >= _e603);
                            if _e1061 {
                                phi_4858_ = true;
                            } else {
                                phi_4858_ = (_e818 <= 0f);
                            }
                            let _e1064 = phi_4858_;
                            if _e635 {
                                if (_e1056.w < 1f) {
                                    let _e1067 = (_e645.x != _e645.x);
                                    if _e1067 {
                                        phi_16158_ = true;
                                    } else {
                                        phi_16158_ = (_e818 >= _e645.x);
                                    }
                                    let _e1070 = phi_16158_;
                                    let _e1072 = (select(_e645.x, _e818, _e1070) > _e613);
                                    if _e1072 {
                                        if _e1067 {
                                            phi_16173_ = true;
                                        } else {
                                            phi_16173_ = (_e818 <= _e645.x);
                                        }
                                        let _e1075 = phi_16173_;
                                        phi_4876_ = (select(_e645.x, _e818, _e1075) < _e608);
                                    } else {
                                        phi_4876_ = bool();
                                    }
                                    let _e1079 = phi_4876_;
                                    phi_4878_ = _e1079;
                                    phi_4879_ = !(_e1072);
                                } else {
                                    phi_4878_ = bool();
                                    phi_4879_ = true;
                                }
                                let _e1082 = phi_4878_;
                                let _e1084 = phi_4879_;
                                phi_4880_ = _e1082;
                                phi_4881_ = _e1084;
                            } else {
                                phi_4880_ = bool();
                                phi_4881_ = true;
                            }
                            let _e1086 = phi_4880_;
                            let _e1088 = phi_4881_;
                            let _e1089 = select(_e1086, false, _e1088);
                            if _e1089 {
                                phi_4905_ = true;
                            } else {
                                if _e1064 {
                                    phi_4904_ = false;
                                } else {
                                    if _e682 {
                                        phi_4903_ = true;
                                    } else {
                                        if _e635 {
                                            phi_4902_ = true;
                                        } else {
                                            phi_4902_ = (_e422 != 0f);
                                        }
                                        let _e1092 = phi_4902_;
                                        phi_4903_ = _e1092;
                                    }
                                    let _e1094 = phi_4903_;
                                    phi_4904_ = _e1094;
                                }
                                let _e1096 = phi_4904_;
                                phi_4905_ = _e1096;
                            }
                            let _e1098 = phi_4905_;
                            if _e1098 {
                                if _e1064 {
                                    let _e1100 = select(_e608, _e613, (_e818 <= 0f));
                                    let _e1101 = (_e645.x - _e1100);
                                    let _e1104 = (_e1101 / (_e1101 - (_e818 - _e1100)));
                                    let _e1118 = (_e1104 - ((_e1101 + (_e1104 * (_e723 + (_e1104 * (_e830 + (_e1104 * _e838)))))) / (_e723 + (_e1104 * ((2f * _e830) + ((3f * _e1104) * _e838))))));
                                    let _e1120 = select(_e1118, 0f, (_e1118 < 0f));
                                    let _e1122 = select(_e1120, 1f, (_e1120 > 1f));
                                    phi_4972_ = (_e645 + vec4<f32>(((_e723 + ((_e830 + (_e838 * _e1122)) * _e1122)) * _e1122), ((_e725 + ((_e831 + (_e839 * _e1122)) * _e1122)) * _e1122), ((_e727 + ((_e832 + (_e840 * _e1122)) * _e1122)) * _e1122), ((_e729 + ((_e833 + (_e841 * _e1122)) * _e1122)) * _e1122)));
                                    phi_4973_ = _e1122;
                                } else {
                                    phi_4972_ = _e821;
                                    phi_4973_ = 1f;
                                }
                                let _e1146 = phi_4972_;
                                let _e1148 = phi_4973_;
                                let _e1149 = (0.11270166f * _e1148);
                                let _e1160 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e1149)) * _e1149)) * _e1149));
                                let _e1167 = (2f * _e554);
                                let _e1168 = (_e422 * _e543);
                                let _e1172 = ((_e1160 * (_e1167 - (_e1168 * _e1160))) / ((1f - (_e444 * _e1160)) * (1f - (_e445 * _e1160))));
                                let _e1173 = (_e422 * (_e645.w + ((_e729 + ((_e833 + (_e841 * _e1149)) * _e1149)) * _e1149)));
                                let _e1183 = (0.5f * _e1148);
                                let _e1194 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e1183)) * _e1183)) * _e1183));
                                let _e1204 = ((_e1194 * (_e1167 - (_e1168 * _e1194))) / ((1f - (_e444 * _e1194)) * (1f - (_e445 * _e1194))));
                                let _e1205 = (_e422 * (_e645.w + ((_e729 + ((_e833 + (_e841 * _e1183)) * _e1183)) * _e1183)));
                                let _e1216 = (0.88729835f * _e1148);
                                let _e1227 = (_e645.x + ((_e723 + ((_e830 + (_e838 * _e1216)) * _e1216)) * _e1216));
                                let _e1237 = ((_e1227 * (_e1167 - (_e1168 * _e1227))) / ((1f - (_e444 * _e1227)) * (1f - (_e445 * _e1227))));
                                let _e1238 = (_e422 * (_e645.w + ((_e729 + ((_e833 + (_e841 * _e1216)) * _e1216)) * _e1216)));
                                let _e1257 = (_e721 * _e1148);
                                let _e1258 = (_e1257 * 0.055555556f);
                                let _e1259 = ((((_e422 * (_e1172 + _e1237)) * 5f) + ((_e422 * _e1204) * 8f)) * _e1258);
                                let _e1260 = ((((((_e554 * ((1f / (_e1160 * _e1160)) + (_e1173 * _e1173))) + ((2f / _e1160) * (_e554 + _e1172))) + ((_e554 * ((1f / (_e1227 * _e1227)) + (_e1238 * _e1238))) + ((2f / _e1227) * (_e554 + _e1237)))) * 5f) + (((_e554 * ((1f / (_e1194 * _e1194)) + (_e1205 * _e1205))) + ((2f / _e1194) * (_e554 + _e1204))) * 8f)) * _e1258);
                                if _e1089 {
                                    let _e1266 = global_1.member.member_5[3u];
                                    let _e1267 = (4.8f * _e1266);
                                    let _e1269 = (6.5f + (1.4f * _e607));
                                    let _e1270 = (3.6f * _e1269);
                                    if (_e612 != _e612) {
                                        phi_16188_ = true;
                                    } else {
                                        phi_16188_ = (_e1270 <= _e612);
                                    }
                                    let _e1274 = phi_16188_;
                                    let _e1275 = select(_e612, _e1270, _e1274);
                                    let _e1276 = (1f / _e1275);
                                    let _e1280 = global_1.member.member_5[2u];
                                    if (_e1280 <= 0f) {
                                        phi_6272_ = vec4<f32>();
                                        phi_6273_ = true;
                                        phi_6274_ = false;
                                    } else {
                                        if (_e1056.w >= 0.99999f) {
                                            phi_6269_ = vec4<f32>();
                                            phi_6270_ = true;
                                            phi_6271_ = false;
                                        } else {
                                            let _e1285 = (_e645.w != _e645.w);
                                            if _e1285 {
                                                phi_16203_ = true;
                                            } else {
                                                phi_16203_ = (_e1146.w <= _e645.w);
                                            }
                                            let _e1288 = phi_16203_;
                                            if (select(_e645.w, _e1146.w, _e1288) >= _e1267) {
                                                phi_6266_ = vec4<f32>();
                                                phi_6267_ = true;
                                                phi_6268_ = false;
                                            } else {
                                                if _e1285 {
                                                    phi_16218_ = true;
                                                } else {
                                                    phi_16218_ = (_e1146.w >= _e645.w);
                                                }
                                                let _e1293 = phi_16218_;
                                                let _e1295 = (_e1266 * -4.8f);
                                                if (select(_e645.w, _e1146.w, _e1293) <= _e1295) {
                                                    phi_6263_ = vec4<f32>();
                                                    phi_6264_ = true;
                                                    phi_6265_ = false;
                                                } else {
                                                    let _e1298 = (_e645.x != _e645.x);
                                                    if _e1298 {
                                                        phi_16233_ = true;
                                                    } else {
                                                        phi_16233_ = (_e1146.x <= _e645.x);
                                                    }
                                                    let _e1301 = phi_16233_;
                                                    if (select(_e645.x, _e1146.x, _e1301) >= _e608) {
                                                        phi_6260_ = vec4<f32>();
                                                        phi_6261_ = true;
                                                        phi_6262_ = false;
                                                    } else {
                                                        if _e1298 {
                                                            phi_16248_ = true;
                                                        } else {
                                                            phi_16248_ = (_e1146.x >= _e645.x);
                                                        }
                                                        let _e1306 = phi_16248_;
                                                        let _e1308 = (select(_e645.x, _e1146.x, _e1306) <= _e1276);
                                                        if _e1308 {
                                                            phi_6258_ = vec4<f32>();
                                                            phi_6259_ = false;
                                                        } else {
                                                            let _e1309 = (_e1146.x - _e645.x);
                                                            let _e1311 = (_e1146.y - _e645.y);
                                                            let _e1313 = (_e1146.z - _e645.z);
                                                            let _e1314 = (_e1146.w - _e645.w);
                                                            if (_e1309 == 0f) {
                                                                phi_5192_ = vec2<f32>(0f, 1f);
                                                            } else {
                                                                let _e1317 = ((_e1276 - _e645.x) / _e1309);
                                                                let _e1319 = ((_e608 - _e645.x) / _e1309);
                                                                let _e1320 = (_e1317 != _e1317);
                                                                if _e1320 {
                                                                    phi_16263_ = true;
                                                                } else {
                                                                    phi_16263_ = (_e1319 <= _e1317);
                                                                }
                                                                let _e1323 = phi_16263_;
                                                                let _e1324 = select(_e1317, _e1319, _e1323);
                                                                if (_e1324 != _e1324) {
                                                                    phi_16278_ = true;
                                                                } else {
                                                                    phi_16278_ = (0f >= _e1324);
                                                                }
                                                                let _e1328 = phi_16278_;
                                                                if _e1320 {
                                                                    phi_16293_ = true;
                                                                } else {
                                                                    phi_16293_ = (_e1319 >= _e1317);
                                                                }
                                                                let _e1332 = phi_16293_;
                                                                let _e1333 = select(_e1317, _e1319, _e1332);
                                                                if (_e1333 != _e1333) {
                                                                    phi_16308_ = true;
                                                                } else {
                                                                    phi_16308_ = (1f <= _e1333);
                                                                }
                                                                let _e1337 = phi_16308_;
                                                                phi_5192_ = vec2<f32>(select(_e1324, 0f, _e1328), select(_e1333, 1f, _e1337));
                                                            }
                                                            let _e1341 = phi_5192_;
                                                            if (_e1314 == 0f) {
                                                                phi_5211_ = vec2<f32>(0f, 1f);
                                                            } else {
                                                                let _e1346 = ((_e1295 - _e645.w) / _e1314);
                                                                let _e1348 = ((_e1267 - _e645.w) / _e1314);
                                                                let _e1349 = (_e1346 != _e1346);
                                                                if _e1349 {
                                                                    phi_16323_ = true;
                                                                } else {
                                                                    phi_16323_ = (_e1348 <= _e1346);
                                                                }
                                                                let _e1352 = phi_16323_;
                                                                let _e1353 = select(_e1346, _e1348, _e1352);
                                                                if (_e1353 != _e1353) {
                                                                    phi_16338_ = true;
                                                                } else {
                                                                    phi_16338_ = (0f >= _e1353);
                                                                }
                                                                let _e1357 = phi_16338_;
                                                                if _e1349 {
                                                                    phi_16353_ = true;
                                                                } else {
                                                                    phi_16353_ = (_e1348 >= _e1346);
                                                                }
                                                                let _e1361 = phi_16353_;
                                                                let _e1362 = select(_e1346, _e1348, _e1361);
                                                                if (_e1362 != _e1362) {
                                                                    phi_16368_ = true;
                                                                } else {
                                                                    phi_16368_ = (1f <= _e1362);
                                                                }
                                                                let _e1366 = phi_16368_;
                                                                phi_5211_ = vec2<f32>(select(_e1353, 0f, _e1357), select(_e1362, 1f, _e1366));
                                                            }
                                                            let _e1370 = phi_5211_;
                                                            if (_e1341.x != _e1341.x) {
                                                                phi_16383_ = true;
                                                            } else {
                                                                phi_16383_ = (_e1370.x >= _e1341.x);
                                                            }
                                                            let _e1376 = phi_16383_;
                                                            let _e1377 = select(_e1341.x, _e1370.x, _e1376);
                                                            if (_e1341.y != _e1341.y) {
                                                                phi_16398_ = true;
                                                            } else {
                                                                phi_16398_ = (_e1370.y <= _e1341.y);
                                                            }
                                                            let _e1381 = phi_16398_;
                                                            let _e1382 = select(_e1341.y, _e1370.y, _e1381);
                                                            if (_e1382 <= _e1377) {
                                                                phi_6253_ = vec4<f32>();
                                                                phi_6254_ = true;
                                                            } else {
                                                                let _e1384 = (_e555 * _e1257);
                                                                let _e1385 = (_e543 * _e1257);
                                                                let _e1386 = (_e645.x + _e1146.x);
                                                                let _e1388 = (_e1386 * 0.5f);
                                                                let _e1389 = ((_e645.w + _e1146.w) * 0.5f);
                                                                let _e1395 = (_e1384 * _e1384);
                                                                let _e1398 = ((((_e1311 * _e1311) + (_e1313 * _e1313)) + (_e1314 * _e1314)) - ((_e1395 * _e1389) * _e1389));
                                                                let _e1400 = (_e1398 - (_e1385 * _e1385));
                                                                let _e1401 = (_e1385 - _e1384);
                                                                let _e1413 = ((_e1386 * 0.25f) * ((_e1395 - _e1398) + (_e1388 * ((3f * (_e1400 + (_e1401 * _e1401))) - (((_e550 * _e422) * _e1400) * _e1388)))));
                                                                let _e1414 = (_e1382 - _e1377);
                                                                let _e1416 = ((2f * _e473) / _e414);
                                                                let _e1418 = (_e1377 + (0.5f * _e1414));
                                                                let _e1424 = ((_e645.x + (_e1309 * _e1418)) - ((_e1413 * _e1418) * (1f - _e1418)));
                                                                if (_e1276 <= _e608) {
                                                                } else {
                                                                    phi_25822_ = true;
                                                                    phi_12364_ = bool();
                                                                    phi_12363_ = bool();
                                                                    phi_12362_ = bool();
                                                                    phi_12361_ = bool();
                                                                    phi_12360_ = bool();
                                                                    phi_12359_ = vec4<f32>();
                                                                    phi_12358_ = vec4<f32>();
                                                                    phi_12357_ = vec2<f32>();
                                                                    phi_12356_ = f32();
                                                                    phi_12355_ = f32();
                                                                    phi_12354_ = f32();
                                                                    phi_12353_ = f32();
                                                                    phi_12352_ = f32();
                                                                    phi_12351_ = f32();
                                                                    phi_12350_ = f32();
                                                                    phi_12349_ = f32();
                                                                    phi_12348_ = f32();
                                                                    phi_12347_ = f32();
                                                                    phi_12346_ = f32();
                                                                    phi_12345_ = f32();
                                                                    phi_12344_ = f32();
                                                                    phi_12343_ = f32();
                                                                    break;
                                                                }
                                                                let _e1427 = select(_e1424, _e1276, (_e1424 < _e1276));
                                                                let _e1430 = (1f / select(_e1427, _e608, (_e1427 > _e608)));
                                                                if (_e1430 < 8f) {
                                                                    if (_e1430 < 4f) {
                                                                        let _e1575 = global_1.member.member_6[0u];
                                                                        let _e1579 = global_1.member.member_6[1u];
                                                                        let _e1581 = ((_e1430 - 2f) * 0.5f);
                                                                        if (_e1581 != _e1581) {
                                                                            phi_16413_ = true;
                                                                        } else {
                                                                            phi_16413_ = (0f >= _e1581);
                                                                        }
                                                                        let _e1585 = phi_16413_;
                                                                        let _e1586 = select(_e1581, 0f, _e1585);
                                                                        let _e1587 = (1f - _e1586);
                                                                        phi_5361_ = vec4<f32>(((_e1575.x * _e1587) + (_e1579.x * _e1586)), ((_e1575.y * _e1587) + (_e1579.y * _e1586)), ((_e1575.z * _e1587) + (_e1579.z * _e1586)), ((_e1575.w * _e1587) + (_e1579.w * _e1586)));
                                                                    } else {
                                                                        let _e1543 = global_1.member.member_6[1u];
                                                                        let _e1547 = global_1.member.member_6[2u];
                                                                        let _e1549 = ((_e1430 - 4f) * 0.25f);
                                                                        let _e1550 = (1f - _e1549);
                                                                        phi_5361_ = vec4<f32>(((_e1543.x * _e1550) + (_e1547.x * _e1549)), ((_e1543.y * _e1550) + (_e1547.y * _e1549)), ((_e1543.z * _e1550) + (_e1547.z * _e1549)), ((_e1543.w * _e1550) + (_e1547.w * _e1549)));
                                                                    }
                                                                    let _e1610 = phi_5361_;
                                                                    phi_5463_ = _e1610;
                                                                } else {
                                                                    if (_e1430 < 16f) {
                                                                        let _e1508 = global_1.member.member_6[2u];
                                                                        let _e1512 = global_1.member.member_6[3u];
                                                                        let _e1514 = ((_e1430 - 8f) * 0.125f);
                                                                        let _e1515 = (1f - _e1514);
                                                                        phi_5462_ = vec4<f32>(((_e1508.x * _e1515) + (_e1512.x * _e1514)), ((_e1508.y * _e1515) + (_e1512.y * _e1514)), ((_e1508.z * _e1515) + (_e1512.z * _e1514)), ((_e1508.w * _e1515) + (_e1512.w * _e1514)));
                                                                    } else {
                                                                        if (_e1430 < 32f) {
                                                                            let _e1474 = global_1.member.member_6[3u];
                                                                            let _e1478 = global_1.member.member_6[4u];
                                                                            let _e1480 = ((_e1430 - 16f) * 0.0625f);
                                                                            let _e1481 = (1f - _e1480);
                                                                            phi_5461_ = vec4<f32>(((_e1474.x * _e1481) + (_e1478.x * _e1480)), ((_e1474.y * _e1481) + (_e1478.y * _e1480)), ((_e1474.z * _e1481) + (_e1478.z * _e1480)), ((_e1474.w * _e1481) + (_e1478.w * _e1480)));
                                                                        } else {
                                                                            let _e1437 = global_1.member.member_6[4u];
                                                                            let _e1441 = global_1.member.member_6[5u];
                                                                            let _e1443 = ((_e1430 - 32f) * 0.03125f);
                                                                            if (_e1443 != _e1443) {
                                                                                phi_16428_ = true;
                                                                            } else {
                                                                                phi_16428_ = (1f <= _e1443);
                                                                            }
                                                                            let _e1447 = phi_16428_;
                                                                            let _e1448 = select(_e1443, 1f, _e1447);
                                                                            let _e1449 = (1f - _e1448);
                                                                            phi_5461_ = vec4<f32>(((_e1437.x * _e1449) + (_e1441.x * _e1448)), ((_e1437.y * _e1449) + (_e1441.y * _e1448)), ((_e1437.z * _e1449) + (_e1441.z * _e1448)), ((_e1437.w * _e1449) + (_e1441.w * _e1448)));
                                                                        }
                                                                        let _e1504 = phi_5461_;
                                                                        phi_5462_ = _e1504;
                                                                    }
                                                                    let _e1538 = phi_5462_;
                                                                    phi_5463_ = _e1538;
                                                                }
                                                                let _e1612 = phi_5463_;
                                                                let _e1614 = (_e1266 * _e1612.y);
                                                                let _e1617 = ((_e645.w + (_e1377 * _e1314)) / _e1614);
                                                                let _e1619 = ((_e1314 * _e1414) / _e1614);
                                                                let _e1620 = (_e1617 + _e1619);
                                                                let _e1621 = (_e1617 != _e1617);
                                                                if _e1621 {
                                                                    phi_16443_ = true;
                                                                } else {
                                                                    phi_16443_ = (_e1620 <= _e1617);
                                                                }
                                                                let _e1624 = phi_16443_;
                                                                if (select(_e1617, _e1620, _e1624) >= 4f) {
                                                                    phi_6243_ = vec4<f32>();
                                                                    phi_6244_ = true;
                                                                    phi_6245_ = false;
                                                                } else {
                                                                    if _e1621 {
                                                                        phi_16458_ = true;
                                                                    } else {
                                                                        phi_16458_ = (_e1620 >= _e1617);
                                                                    }
                                                                    let _e1629 = phi_16458_;
                                                                    let _e1631 = (select(_e1617, _e1620, _e1629) <= -4f);
                                                                    if _e1631 {
                                                                        phi_6241_ = vec4<f32>();
                                                                        phi_6242_ = false;
                                                                    } else {
                                                                        if (_e1619 == 0f) {
                                                                            phi_5502_ = vec2<f32>(0f, 1f);
                                                                        } else {
                                                                            let _e1634 = ((-4f - _e1617) / _e1619);
                                                                            let _e1636 = ((4f - _e1617) / _e1619);
                                                                            let _e1637 = (_e1634 != _e1634);
                                                                            if _e1637 {
                                                                                phi_16473_ = true;
                                                                            } else {
                                                                                phi_16473_ = (_e1636 <= _e1634);
                                                                            }
                                                                            let _e1640 = phi_16473_;
                                                                            let _e1641 = select(_e1634, _e1636, _e1640);
                                                                            if (_e1641 != _e1641) {
                                                                                phi_16488_ = true;
                                                                            } else {
                                                                                phi_16488_ = (0f >= _e1641);
                                                                            }
                                                                            let _e1645 = phi_16488_;
                                                                            if _e1637 {
                                                                                phi_16503_ = true;
                                                                            } else {
                                                                                phi_16503_ = (_e1636 >= _e1634);
                                                                            }
                                                                            let _e1649 = phi_16503_;
                                                                            let _e1650 = select(_e1634, _e1636, _e1649);
                                                                            if (_e1650 != _e1650) {
                                                                                phi_16518_ = true;
                                                                            } else {
                                                                                phi_16518_ = (1f <= _e1650);
                                                                            }
                                                                            let _e1654 = phi_16518_;
                                                                            phi_5502_ = vec2<f32>(select(_e1641, 0f, _e1645), select(_e1650, 1f, _e1654));
                                                                        }
                                                                        let _e1658 = phi_5502_;
                                                                        let _e1662 = (_e1377 + (_e1414 * _e1658.x));
                                                                        let _e1664 = (_e1414 * (_e1658.y - _e1658.x));
                                                                        let _e1666 = (_e1617 + (_e1619 * _e1658.x));
                                                                        let _e1668 = ((_e1314 * _e1664) / _e1614);
                                                                        let _e1669 = (_e1666 + _e1668);
                                                                        let _e1670 = function_6(_e1666, _e1669, 0.19f);
                                                                        let _e1673 = (_e1670.x * 0.21f);
                                                                        let _e1675 = function_6(_e1666, _e1669, 0.77f);
                                                                        let _e1680 = function_6(_e1666, _e1669, 1.85f);
                                                                        let _e1683 = (_e1680.x * 0.053f);
                                                                        let _e1687 = ((_e1673 + (_e1675.x * 0.19f)) + _e1683);
                                                                        if (_e1687 <= 0.000001f) {
                                                                            phi_6236_ = vec4<f32>();
                                                                            phi_6237_ = true;
                                                                        } else {
                                                                            let _e1690 = ((((_e1670.y * 0.21f) + (_e1675.y * 0.19f)) + (_e1680.y * 0.053f)) / _e1687);
                                                                            let _e1692 = select(_e1690, 0f, (_e1690 < 0f));
                                                                            let _e1696 = (_e1662 + (_e1664 * select(_e1692, 1f, (_e1692 > 1f))));
                                                                            let _e1704 = (_e645.w + (_e1314 * _e1696));
                                                                            let _e1708 = ((_e645.x + (_e1309 * _e1696)) - ((_e1413 * _e1696) * (1f - _e1696)));
                                                                            if (_e1708 <= _e1276) {
                                                                                phi_6226_ = vec4<f32>();
                                                                                phi_6227_ = true;
                                                                                phi_6228_ = false;
                                                                            } else {
                                                                                let _e1710 = (_e1708 >= _e608);
                                                                                if _e1710 {
                                                                                    phi_6224_ = vec4<f32>();
                                                                                    phi_6225_ = false;
                                                                                } else {
                                                                                    let _e1711 = (1f / _e1708);
                                                                                    let _e1712 = (_e1711 / _e1269);
                                                                                    let _e1714 = ((_e1712 * _e1712) * _e1712);
                                                                                    let _e1717 = (5f * (1f - (_e1711 / _e1275)));
                                                                                    let _e1719 = select(_e1717, 0f, (_e1717 < 0f));
                                                                                    let _e1721 = select(_e1719, 1f, (_e1719 > 1f));
                                                                                    let _e1726 = (_e607 * _e1708);
                                                                                    let _e1728 = (16f * (1f - _e1726));
                                                                                    if (_e1728 != _e1728) {
                                                                                        phi_16539_ = true;
                                                                                    } else {
                                                                                        phi_16539_ = (1f <= _e1728);
                                                                                    }
                                                                                    let _e1732 = phi_16539_;
                                                                                    let _e1733 = select(_e1728, 1f, _e1732);
                                                                                    let _e1741 = ((((_e1721 * _e1721) * (3f - (2f * _e1721))) * ((_e1733 * _e1733) * (3f - (2f * _e1733)))) / (1f + (_e1714 * _e1714)));
                                                                                    let _e1743 = (_e1708 * sqrt(_e1708));
                                                                                    let _e1744 = (_e422 * _e1743);
                                                                                    let _e1745 = (1f + _e1744);
                                                                                    let _e1746 = (_e1743 / _e1745);
                                                                                    let _e1747 = (_e1704 * _e1704);
                                                                                    let _e1749 = ((_e436 * _e1708) * _e1708);
                                                                                    let _e1751 = (1f + (_e1749 * _e1747));
                                                                                    let _e1753 = (1f + (_e1744 * _e1747));
                                                                                    let _e1756 = (1f - _e1747);
                                                                                    let _e1763 = ((_e1745 * _e1745) - (_e1708 * (((1f + _e1749) * _e1756) + (((2f * _e1753) * _e1753) / _e1751))));
                                                                                    if (_e1763 != _e1763) {
                                                                                        phi_16560_ = true;
                                                                                    } else {
                                                                                        phi_16560_ = (0.00000001f >= _e1763);
                                                                                    }
                                                                                    let _e1770 = phi_16560_;
                                                                                    let _e1773 = (((_e554 * _e1745) - (_e543 * _e1743)) / sqrt(select(_e1763, 0.00000001f, _e1770)));
                                                                                    let _e1775 = (_e1280 * _e1612.x);
                                                                                    let _e1783 = ((((((_e1775 * _e1687) * _e1741) * _e1773) * _e1751) * _e1711) * ((_e1257 * _e1664) / _e1614));
                                                                                    let _e1784 = (_e1783 <= 0.000001f);
                                                                                    if _e1784 {
                                                                                        phi_6223_ = vec4<f32>();
                                                                                    } else {
                                                                                        let _e1788 = (_e637.y + (_e1260 * _e1696));
                                                                                        let _e1790 = ((_e1416 * _e1788) * _e1708);
                                                                                        let _e1796 = (((_e1309 + (_e1413 * ((2f * _e1696) - 1f))) * _e1664) * _e1711);
                                                                                        let _e1801 = ((((_e1385 / _e1756) + _e1259) - (_e1746 * _e1260)) * _e1664);
                                                                                        let _e1802 = (_e1704 / _e1614);
                                                                                        let _e1804 = (0.42f + abs(_e1802));
                                                                                        let _e1821 = sqrt(((_e1790 * _e1790) + ((((0.085f * (((_e1796 * _e1796) + ((0.028f * _e1801) * _e1801)) + ((0.00024f * _e1668) * _e1668))) * _e1804) * _e1804) / ((_e1804 * _e1804) + (_e1668 * _e1668)))));
                                                                                        let _e1824 = ((_e607 * sqrt(_e607)) + _e422);
                                                                                        let _e1825 = (8.5f * _e1824);
                                                                                        let _e1829 = global_1.member.member[3u];
                                                                                        let _e1831 = ((_e1829 - _e1788) / _e1825);
                                                                                        let _e1832 = floor(_e1831);
                                                                                        let _e1833 = (_e1831 - _e1832);
                                                                                        let _e1835 = ((2f * _e1833) - 0.5f);
                                                                                        let _e1837 = select(_e1835, 0f, (_e1835 < 0f));
                                                                                        let _e1839 = select(_e1837, 1f, (_e1837 > 1f));
                                                                                        let _e1843 = ((_e1839 * _e1839) * (3f - (2f * _e1839)));
                                                                                        let _e1844 = (_e1746 * _e1825);
                                                                                        let _e1848 = global_1.member.member_1[3u];
                                                                                        let _e1852 = (((_e1848 + atan2((_e645.z + (_e1313 * _e1696)), (_e645.y + (_e1311 * _e1696)))) - (_e637.x + (_e1259 * _e1696))) * 0.15915494f);
                                                                                        let _e1854 = (_e1852 - floor(_e1852));
                                                                                        let _e1855 = log(_e1726);
                                                                                        if (_e1843 < 1f) {
                                                                                            let _e1857 = (_e1832 * 0.618034f);
                                                                                            let _e1863 = function_8(((3.1f * (_e1857 - floor(_e1857))) - _e1855), _e1854, _e1802, (_e1844 * _e1833), _e1821);
                                                                                            phi_5757_ = (_e1863 * (1f - _e1843));
                                                                                        } else {
                                                                                            phi_5757_ = vec2<f32>(0f, 0f);
                                                                                        }
                                                                                        let _e1867 = phi_5757_;
                                                                                        if (_e1843 > 0f) {
                                                                                            let _e1870 = ((_e1832 + 1f) * 0.618034f);
                                                                                            let _e1877 = function_8(((3.1f * (_e1870 - floor(_e1870))) - _e1855), _e1854, _e1802, (_e1844 * (_e1833 - 1f)), _e1821);
                                                                                            phi_5780_ = vec2<f32>((_e1867.x + (_e1877.x * _e1843)), (_e1867.y + (_e1877.y * _e1843)));
                                                                                        } else {
                                                                                            phi_5780_ = _e1867;
                                                                                        }
                                                                                        let _e1888 = phi_5780_;
                                                                                        let _e1895 = sqrt((1f - ((2f * _e1843) * (1f - _e1843))));
                                                                                        let _e1896 = (_e1888.x / _e1895);
                                                                                        let _e1899 = exp2((3.65f * _e1896));
                                                                                        let _e1903 = (0.12f + (_e1899 / (1f + (0.24f * _e1899))));
                                                                                        let _e1905 = ((0.32f * _e1783) * _e1903);
                                                                                        let _e1906 = (_e1673 / _e1687);
                                                                                        let _e1915 = (_e1612.w * exp2((((2.4f + (1.05f * _e1612.w)) * (_e1888.y / _e1895)) + (0.85f * _e1896))));
                                                                                        let _e1918 = (_e1915 / (1f + (0.25f * _e1915)));
                                                                                        let _e1930 = (1f - sqrt(_e1726));
                                                                                        if (_e1930 != _e1930) {
                                                                                            phi_16602_ = true;
                                                                                        } else {
                                                                                            phi_16602_ = (0f >= _e1930);
                                                                                        }
                                                                                        let _e1934 = phi_16602_;
                                                                                        let _e1941 = (((_e1612.z * sqrt(sqrt(((((17.651384f * _e1726) * _e1726) * _e1726) * select(_e1930, 0f, _e1934))))) * (((0.82f + (0.18f * _e1906)) + (0.23f * (_e1683 / _e1687))) + (0.115f * _e1918))) / _e1773);
                                                                                        let _e1946 = ((0.32f + (0.38f * _e1906)) * (0.15f + (1.13f * _e1918)));
                                                                                        if (_e1941 != _e1941) {
                                                                                            phi_16617_ = true;
                                                                                        } else {
                                                                                            phi_16617_ = (1.85f <= _e1941);
                                                                                        }
                                                                                        let _e1950 = phi_16617_;
                                                                                        let _e1952 = function_2(select(_e1941, 1.85f, _e1950));
                                                                                        let _e1954 = (_e1952.x * _e1946);
                                                                                        let _e1956 = (_e1952.y * _e1946);
                                                                                        let _e1958 = (_e1952.z * _e1946);
                                                                                        if (_e1666 > 0f) {
                                                                                            phi_5852_ = (_e1669 > 0f);
                                                                                        } else {
                                                                                            phi_5852_ = true;
                                                                                        }
                                                                                        let _e1963 = phi_5852_;
                                                                                        if _e1963 {
                                                                                            if (_e1666 < 0f) {
                                                                                                phi_5865_ = (_e1669 < 0f);
                                                                                            } else {
                                                                                                phi_5865_ = true;
                                                                                            }
                                                                                            let _e1968 = phi_5865_;
                                                                                            if _e1968 {
                                                                                                let _e1973 = ((1f - _e1056.w) * (1f - exp2((-1.442695f * _e1905))));
                                                                                                phi_5892_ = vec4<f32>((_e1056.x + (_e1954 * _e1973)), (_e1056.y + (_e1956 * _e1973)), (_e1056.z + (_e1958 * _e1973)), (_e1056.w + _e1973));
                                                                                            } else {
                                                                                                phi_5892_ = vec4<f32>();
                                                                                            }
                                                                                            let _e1986 = phi_5892_;
                                                                                            phi_5894_ = _e1986;
                                                                                            phi_5895_ = !(_e1968);
                                                                                        } else {
                                                                                            phi_5894_ = vec4<f32>();
                                                                                            phi_5895_ = true;
                                                                                        }
                                                                                        let _e1989 = phi_5894_;
                                                                                        let _e1991 = phi_5895_;
                                                                                        if _e1991 {
                                                                                            let _e1993 = (_e1666 / -(_e1668));
                                                                                            let _e1995 = select(_e1993, 0f, (_e1993 < 0f));
                                                                                            let _e1997 = select(_e1995, 1f, (_e1995 > 1f));
                                                                                            let _e1999 = (_e1662 + (_e1664 * _e1997));
                                                                                            let _e2005 = ((1f - _e1056.w) * (1f - exp2(((-1.442695f * _e1997) * _e1905))));
                                                                                            let _e2010 = (_e1056.x + (_e1954 * _e2005));
                                                                                            let _e2012 = (_e1056.y + (_e1956 * _e2005));
                                                                                            let _e2014 = (_e1056.z + (_e1958 * _e2005));
                                                                                            let _e2015 = (_e1056.w + _e2005);
                                                                                            let _e2016 = vec4<f32>(_e2010, _e2012, _e2014, _e2015);
                                                                                            let _e2026 = ((_e645.x + (_e1309 * _e1999)) - ((_e1413 * _e1999) * (1f - _e1999)));
                                                                                            if (_e2026 > _e1276) {
                                                                                                if (_e2026 < _e608) {
                                                                                                    let _e2034 = (_e2026 * sqrt(_e2026));
                                                                                                    let _e2038 = ((1f - (3f * _e2026)) + (_e550 * _e2034));
                                                                                                    if (_e2038 != _e2038) {
                                                                                                        phi_16632_ = true;
                                                                                                    } else {
                                                                                                        phi_16632_ = (0f >= _e2038);
                                                                                                    }
                                                                                                    let _e2042 = phi_16632_;
                                                                                                    let _e2048 = (sqrt(select(_e2038, 0f, _e2042)) / (_e554 + ((_e555 - _e543) * _e2034)));
                                                                                                    let _e2049 = (1f / _e2026);
                                                                                                    let _e2052 = ((_e1848 + atan2((_e645.z + (_e1313 * _e1999)), (_e645.y + (_e1311 * _e1999)))) - (_e637.x + (_e1259 * _e1999)));
                                                                                                    let _e2057 = (((abs(_e1314) * _e2026) * _e2048) / _e1257);
                                                                                                    let _e2059 = select(_e2057, 0.08f, (_e2057 < 0.08f));
                                                                                                    let _e2070 = (_e607 / _e2049);
                                                                                                    let _e2075 = (1f - sqrt(_e2070));
                                                                                                    if (_e2075 != _e2075) {
                                                                                                        phi_16656_ = true;
                                                                                                    } else {
                                                                                                        phi_16656_ = (0f >= _e2075);
                                                                                                    }
                                                                                                    let _e2079 = phi_16656_;
                                                                                                    let _e2085 = ((_e426 * _e431) * cos((_e2052 - _e1848)));
                                                                                                    let _e2086 = (_e426 * _e432);
                                                                                                    let _e2090 = (_e449 + (_e2049 * (_e2049 - (2f * _e2085))));
                                                                                                    if (_e2090 != _e2090) {
                                                                                                        phi_16671_ = true;
                                                                                                    } else {
                                                                                                        phi_16671_ = (0.0001f >= _e2090);
                                                                                                    }
                                                                                                    let _e2094 = phi_16671_;
                                                                                                    let _e2095 = select(_e2090, 0.0001f, _e2094);
                                                                                                    let _e2096 = (_e2049 - _e2085);
                                                                                                    let _e2106 = ((_e1416 * sqrt((_e2095 * (1f + ((_e2096 * _e2096) / ((_e2086 * _e2086) + (0.095f * _e2095))))))) / _e2049);
                                                                                                    let _e2107 = (7.5f * _e1824);
                                                                                                    let _e2109 = ((_e1829 - (_e637.y + (_e1260 * _e1999))) / _e2107);
                                                                                                    let _e2110 = floor(_e2109);
                                                                                                    let _e2111 = (_e2109 - _e2110);
                                                                                                    let _e2113 = ((2f * _e2111) - 0.5f);
                                                                                                    if (_e2113 != _e2113) {
                                                                                                        phi_16690_ = true;
                                                                                                    } else {
                                                                                                        phi_16690_ = (0f >= _e2113);
                                                                                                    }
                                                                                                    let _e2117 = phi_16690_;
                                                                                                    let _e2118 = select(_e2113, 0f, _e2117);
                                                                                                    if (_e2118 != _e2118) {
                                                                                                        phi_16705_ = true;
                                                                                                    } else {
                                                                                                        phi_16705_ = (1f <= _e2118);
                                                                                                    }
                                                                                                    let _e2122 = phi_16705_;
                                                                                                    let _e2123 = select(_e2118, 1f, _e2122);
                                                                                                    let _e2127 = ((_e2123 * _e2123) * (3f - (2f * _e2123)));
                                                                                                    let _e2131 = (_e2107 / ((_e2049 * sqrt(_e2049)) + _e422));
                                                                                                    let _e2133 = log((_e2049 / _e607));
                                                                                                    let _e2138 = ((_e2052 - (6.2831855f * floor((_e2052 * 0.15915494f)))) * 0.15915494f);
                                                                                                    if (_e2127 < 1f) {
                                                                                                        let _e2140 = (_e2110 * 0.618034f);
                                                                                                        let _e2147 = function_4((_e2133 + (2.7f * (_e2140 - floor(_e2140)))), _e2138, (_e2111 * _e2131), _e2106, _e585);
                                                                                                        phi_6111_ = ((1f - _e2127) * _e2147);
                                                                                                    } else {
                                                                                                        phi_6111_ = 0f;
                                                                                                    }
                                                                                                    let _e2150 = phi_6111_;
                                                                                                    if (_e2127 > 0f) {
                                                                                                        let _e2153 = ((_e2110 + 1f) * 0.618034f);
                                                                                                        let _e2160 = function_4((_e2133 + (2.7f * (_e2153 - floor(_e2153)))), _e2138, ((_e2111 - 1f) * _e2131), _e2106, _e585);
                                                                                                        phi_6129_ = (_e2150 + (_e2127 * _e2160));
                                                                                                    } else {
                                                                                                        phi_6129_ = _e2150;
                                                                                                    }
                                                                                                    let _e2164 = phi_6129_;
                                                                                                    let _e2170 = (_e2164 / sqrt((1f - ((2f * _e2127) * (1f - _e2127)))));
                                                                                                    let _e2173 = (_e2049 / (5.5f + (1.16f * _e607)));
                                                                                                    let _e2174 = (_e2173 * _e2173);
                                                                                                    let _e2175 = (_e2174 * _e2174);
                                                                                                    let _e2182 = (5f * (1f - (_e2049 / _e612)));
                                                                                                    if (_e2182 != _e2182) {
                                                                                                        phi_16738_ = true;
                                                                                                    } else {
                                                                                                        phi_16738_ = (0f >= _e2182);
                                                                                                    }
                                                                                                    let _e2186 = phi_16738_;
                                                                                                    let _e2187 = select(_e2182, 0f, _e2186);
                                                                                                    if (_e2187 != _e2187) {
                                                                                                        phi_16753_ = true;
                                                                                                    } else {
                                                                                                        phi_16753_ = (1f <= _e2187);
                                                                                                    }
                                                                                                    let _e2191 = phi_16753_;
                                                                                                    let _e2192 = select(_e2187, 1f, _e2191);
                                                                                                    let _e2205 = exp2((2.85f * _e2170));
                                                                                                    let _e2211 = function_2((((_e2048 * _e1612.z) * sqrt(sqrt(((((17.651384f * _e2070) * _e2070) * _e2070) * select(_e2075, 0f, _e2079))))) * (1.02f + (0.09f * _e2170))));
                                                                                                    let _e2212 = ((0.36f + ((1.51f * _e2205) / (1f + (0.095f * _e2205)))) * ((0.035f + (0.965f / (1f + (_e2175 * _e2175)))) * ((_e2192 * _e2192) * (3f - (2f * _e2192)))));
                                                                                                    let _e2220 = (1.15f * sqrt(_e1612.w));
                                                                                                    let _e2225 = ((1f - _e2015) * (1f - exp2((-1.442695f * (((_e1775 * _e1741) * (0.65f + (0.25f * _e1903))) / select(_e2059, 1f, (_e2059 > 1f)))))));
                                                                                                    phi_6195_ = vec4<f32>((_e2010 + (((_e2211.x * _e2212) * _e2220) * _e2225)), (_e2012 + (((_e2211.y * _e2212) * _e2220) * _e2225)), (_e2014 + (((_e2211.z * _e2212) * _e2220) * _e2225)), (_e2015 + _e2225));
                                                                                                } else {
                                                                                                    phi_6195_ = _e2016;
                                                                                                }
                                                                                                let _e2235 = phi_6195_;
                                                                                                phi_6196_ = _e2235;
                                                                                            } else {
                                                                                                phi_6196_ = _e2016;
                                                                                            }
                                                                                            let _e2237 = phi_6196_;
                                                                                            let _e2245 = ((1f - _e2237.w) * (1f - exp2(((-1.442695f * (1f - _e1997)) * _e1905))));
                                                                                            phi_6222_ = vec4<f32>((_e2237.x + (_e1954 * _e2245)), (_e2237.y + (_e1956 * _e2245)), (_e2237.z + (_e1958 * _e2245)), (_e2237.w + _e2245));
                                                                                        } else {
                                                                                            phi_6222_ = _e1989;
                                                                                        }
                                                                                        let _e2258 = phi_6222_;
                                                                                        phi_6223_ = _e2258;
                                                                                    }
                                                                                    let _e2260 = phi_6223_;
                                                                                    phi_6224_ = _e2260;
                                                                                    phi_6225_ = _e1784;
                                                                                }
                                                                                let _e2262 = phi_6224_;
                                                                                let _e2264 = phi_6225_;
                                                                                phi_6226_ = _e2262;
                                                                                phi_6227_ = _e1710;
                                                                                phi_6228_ = _e2264;
                                                                            }
                                                                            let _e2266 = phi_6226_;
                                                                            let _e2268 = phi_6227_;
                                                                            let _e2270 = phi_6228_;
                                                                            phi_6236_ = _e2266;
                                                                            phi_6237_ = select(_e2270, true, _e2268);
                                                                        }
                                                                        let _e2273 = phi_6236_;
                                                                        let _e2275 = phi_6237_;
                                                                        phi_6241_ = _e2273;
                                                                        phi_6242_ = _e2275;
                                                                    }
                                                                    let _e2277 = phi_6241_;
                                                                    let _e2279 = phi_6242_;
                                                                    phi_6243_ = _e2277;
                                                                    phi_6244_ = _e1631;
                                                                    phi_6245_ = _e2279;
                                                                }
                                                                let _e2281 = phi_6243_;
                                                                let _e2283 = phi_6244_;
                                                                let _e2285 = phi_6245_;
                                                                phi_6253_ = _e2281;
                                                                phi_6254_ = select(_e2285, true, _e2283);
                                                            }
                                                            let _e2288 = phi_6253_;
                                                            let _e2290 = phi_6254_;
                                                            phi_6258_ = _e2288;
                                                            phi_6259_ = _e2290;
                                                        }
                                                        let _e2292 = phi_6258_;
                                                        let _e2294 = phi_6259_;
                                                        phi_6260_ = _e2292;
                                                        phi_6261_ = _e1308;
                                                        phi_6262_ = _e2294;
                                                    }
                                                    let _e2296 = phi_6260_;
                                                    let _e2298 = phi_6261_;
                                                    let _e2300 = phi_6262_;
                                                    phi_6263_ = _e2296;
                                                    phi_6264_ = _e2298;
                                                    phi_6265_ = _e2300;
                                                }
                                                let _e2302 = phi_6263_;
                                                let _e2304 = phi_6264_;
                                                let _e2306 = phi_6265_;
                                                phi_6266_ = _e2302;
                                                phi_6267_ = _e2304;
                                                phi_6268_ = _e2306;
                                            }
                                            let _e2308 = phi_6266_;
                                            let _e2310 = phi_6267_;
                                            let _e2312 = phi_6268_;
                                            phi_6269_ = _e2308;
                                            phi_6270_ = _e2310;
                                            phi_6271_ = _e2312;
                                        }
                                        let _e2314 = phi_6269_;
                                        let _e2316 = phi_6270_;
                                        let _e2318 = phi_6271_;
                                        phi_6272_ = _e2314;
                                        phi_6273_ = _e2316;
                                        phi_6274_ = _e2318;
                                    }
                                    let _e2320 = phi_6272_;
                                    let _e2322 = phi_6273_;
                                    let _e2324 = phi_6274_;
                                    phi_6283_ = select(_e2320, _e1056, vec4(select(_e2324, true, _e2322)));
                                } else {
                                    phi_6283_ = _e1056;
                                }
                                let _e2329 = phi_6283_;
                                if _e1064 {
                                    phi_6293_ = _e637;
                                } else {
                                    phi_6293_ = vec2<f32>((_e637.x + _e1259), (_e637.y + _e1260));
                                }
                                let _e2336 = phi_6293_;
                                phi_6294_ = _e2336;
                                phi_6295_ = _e2329;
                            } else {
                                phi_6294_ = _e637;
                                phi_6295_ = _e1056;
                            }
                            let _e2338 = phi_6294_;
                            let _e2340 = phi_6295_;
                            if _e1061 {
                                phi_6320_ = vec4<f32>();
                                phi_6321_ = u32();
                                phi_6322_ = false;
                                phi_6323_ = false;
                            } else {
                                let _e2341 = (_e818 <= 0f);
                                if _e2341 {
                                    phi_6317_ = vec4<f32>();
                                    phi_6318_ = u32();
                                } else {
                                    phi_6317_ = vec4<f32>((_e639.x + _e810), (_e639.y + _e811), (_e639.z + _e812), (_e639.w + _e813));
                                    phi_6318_ = (_e641 + 1u);
                                }
                                let _e2349 = phi_6317_;
                                let _e2351 = phi_6318_;
                                phi_6320_ = _e2349;
                                phi_6321_ = _e2351;
                                phi_6322_ = !(_e2341);
                                phi_6323_ = _e2341;
                            }
                            let _e2354 = phi_6320_;
                            let _e2356 = phi_6321_;
                            let _e2358 = phi_6322_;
                            let _e2360 = phi_6323_;
                            phi_6324_ = _e2340;
                            phi_6325_ = _e2338;
                            phi_6328_ = _e2354;
                            phi_6329_ = _e2356;
                            phi_6331_ = _e2358;
                            phi_6332_ = _e1061;
                            phi_6333_ = _e2360;
                        } else {
                            phi_6324_ = vec4<f32>();
                            phi_6325_ = vec2<f32>();
                            phi_6328_ = vec4<f32>();
                            phi_6329_ = u32();
                            phi_6331_ = false;
                            phi_6332_ = false;
                            phi_6333_ = false;
                        }
                        let _e2362 = phi_6324_;
                        let _e2364 = phi_6325_;
                        let _e2366 = phi_6328_;
                        let _e2368 = phi_6329_;
                        let _e2370 = phi_6331_;
                        let _e2372 = phi_6332_;
                        let _e2374 = phi_6333_;
                        phi_6335_ = _e2362;
                        phi_6336_ = _e721;
                        phi_6337_ = _e723;
                        phi_6338_ = _e725;
                        phi_6339_ = _e727;
                        phi_6340_ = _e729;
                        phi_6341_ = _e818;
                        phi_6342_ = _e830;
                        phi_6343_ = _e831;
                        phi_6344_ = _e832;
                        phi_6345_ = _e833;
                        phi_6346_ = _e838;
                        phi_6347_ = _e839;
                        phi_6348_ = _e840;
                        phi_6349_ = _e841;
                        phi_6350_ = _e2364;
                        phi_6353_ = _e2366;
                        phi_6354_ = _e2368;
                        phi_6356_ = _e821;
                        phi_6357_ = _e1058;
                        phi_6358_ = _e2370;
                        phi_6359_ = _e2372;
                        phi_6360_ = _e2374;
                        phi_6361_ = !(_e1060);
                    } else {
                        phi_6335_ = vec4<f32>();
                        phi_6336_ = f32();
                        phi_6337_ = f32();
                        phi_6338_ = f32();
                        phi_6339_ = f32();
                        phi_6340_ = f32();
                        phi_6341_ = f32();
                        phi_6342_ = f32();
                        phi_6343_ = f32();
                        phi_6344_ = f32();
                        phi_6345_ = f32();
                        phi_6346_ = f32();
                        phi_6347_ = f32();
                        phi_6348_ = f32();
                        phi_6349_ = f32();
                        phi_6350_ = vec2<f32>();
                        phi_6353_ = vec4<f32>();
                        phi_6354_ = u32();
                        phi_6356_ = vec4<f32>();
                        phi_6357_ = vec4<f32>();
                        phi_6358_ = false;
                        phi_6359_ = false;
                        phi_6360_ = false;
                        phi_6361_ = false;
                    }
                    let _e2377 = phi_6335_;
                    let _e2379 = phi_6336_;
                    let _e2381 = phi_6337_;
                    let _e2383 = phi_6338_;
                    let _e2385 = phi_6339_;
                    let _e2387 = phi_6340_;
                    let _e2389 = phi_6341_;
                    let _e2391 = phi_6342_;
                    let _e2393 = phi_6343_;
                    let _e2395 = phi_6344_;
                    let _e2397 = phi_6345_;
                    let _e2399 = phi_6346_;
                    let _e2401 = phi_6347_;
                    let _e2403 = phi_6348_;
                    let _e2405 = phi_6349_;
                    let _e2407 = phi_6350_;
                    let _e2409 = phi_6353_;
                    let _e2411 = phi_6354_;
                    let _e2413 = phi_6356_;
                    let _e2415 = phi_6357_;
                    let _e2417 = phi_6358_;
                    let _e2419 = phi_6359_;
                    let _e2421 = phi_6360_;
                    let _e2423 = phi_6361_;
                    phi_6363_ = _e2377;
                    phi_6364_ = _e2379;
                    phi_6365_ = _e2381;
                    phi_6366_ = _e2383;
                    phi_6367_ = _e2385;
                    phi_6368_ = _e2387;
                    phi_6369_ = _e2389;
                    phi_6370_ = _e2391;
                    phi_6371_ = _e2393;
                    phi_6372_ = _e2395;
                    phi_6373_ = _e2397;
                    phi_6374_ = _e2399;
                    phi_6375_ = _e2401;
                    phi_6376_ = _e2403;
                    phi_6377_ = _e2405;
                    phi_6378_ = _e2407;
                    phi_4334_ = _e2409;
                    phi_4336_ = _e2411;
                    phi_4340_ = _e2413;
                    phi_6380_ = _e2415;
                    phi_6381_ = _e2417;
                    phi_6382_ = _e2419;
                    phi_6383_ = _e2421;
                    phi_6385_ = _e2423;
                    phi_6386_ = !(_e675);
                } else {
                    phi_6363_ = vec4<f32>();
                    phi_6364_ = f32();
                    phi_6365_ = f32();
                    phi_6366_ = f32();
                    phi_6367_ = f32();
                    phi_6368_ = f32();
                    phi_6369_ = f32();
                    phi_6370_ = f32();
                    phi_6371_ = f32();
                    phi_6372_ = f32();
                    phi_6373_ = f32();
                    phi_6374_ = f32();
                    phi_6375_ = f32();
                    phi_6376_ = f32();
                    phi_6377_ = f32();
                    phi_6378_ = vec2<f32>();
                    phi_4334_ = vec4<f32>();
                    phi_4336_ = u32();
                    phi_4340_ = vec4<f32>();
                    phi_6380_ = vec4<f32>();
                    phi_6381_ = false;
                    phi_6382_ = false;
                    phi_6383_ = false;
                    phi_6385_ = false;
                    phi_6386_ = false;
                }
                let _e2426 = phi_6363_;
                let _e2428 = phi_6364_;
                let _e2430 = phi_6365_;
                let _e2432 = phi_6366_;
                let _e2434 = phi_6367_;
                let _e2436 = phi_6368_;
                let _e2438 = phi_6369_;
                let _e2440 = phi_6370_;
                let _e2442 = phi_6371_;
                let _e2444 = phi_6372_;
                let _e2446 = phi_6373_;
                let _e2448 = phi_6374_;
                let _e2450 = phi_6375_;
                let _e2452 = phi_6376_;
                let _e2454 = phi_6377_;
                let _e2456 = phi_6378_;
                let _e2458 = phi_4334_;
                let _e2460 = phi_4336_;
                let _e2462 = phi_4340_;
                let _e2464 = phi_6380_;
                let _e2466 = phi_6381_;
                let _e2468 = phi_6382_;
                let _e2470 = phi_6383_;
                let _e2472 = phi_6385_;
                let _e2474 = phi_6386_;
                continue;
                continuing {
                    phi_4330_ = _e2456;
                    phi_4333_ = _e2458;
                    phi_4335_ = _e2460;
                    phi_4337_ = _e2426;
                    phi_4339_ = _e2462;
                    phi_25822_ = false;
                    phi_12364_ = _e2474;
                    phi_12363_ = _e2472;
                    phi_12362_ = !(_e646);
                    phi_12361_ = _e2470;
                    phi_12360_ = _e2468;
                    phi_12359_ = _e2464;
                    phi_12358_ = _e2426;
                    phi_12357_ = _e2456;
                    phi_12356_ = _e2454;
                    phi_12355_ = _e2452;
                    phi_12354_ = _e2450;
                    phi_12353_ = _e2448;
                    phi_12352_ = _e2446;
                    phi_12351_ = _e2444;
                    phi_12350_ = _e2442;
                    phi_12349_ = _e2440;
                    phi_12348_ = _e2438;
                    phi_12347_ = _e2436;
                    phi_12346_ = _e2434;
                    phi_12345_ = _e2432;
                    phi_12344_ = _e2430;
                    phi_12343_ = _e2428;
                    break if !(_e2466);
                }
            }
            let _e2478 = phi_25822_;
            let _e2480 = phi_12364_;
            let _e2482 = phi_12363_;
            let _e2484 = phi_12362_;
            let _e2486 = phi_12361_;
            let _e2488 = phi_12360_;
            let _e2490 = phi_12359_;
            let _e2492 = phi_12358_;
            let _e2494 = phi_12357_;
            let _e2496 = phi_12356_;
            let _e2498 = phi_12355_;
            let _e2500 = phi_12354_;
            let _e2502 = phi_12353_;
            let _e2504 = phi_12352_;
            let _e2506 = phi_12351_;
            let _e2508 = phi_12350_;
            let _e2510 = phi_12349_;
            let _e2512 = phi_12348_;
            let _e2514 = phi_12347_;
            let _e2516 = phi_12346_;
            let _e2518 = phi_12345_;
            let _e2520 = phi_12344_;
            let _e2522 = phi_12343_;
            if _e2478 {
                break;
            }
            if _e2488 {
                phi_6391_ = type_16(_e2492, vec4<f32>(0f, 0f, 0f, -1f));
            } else {
                phi_6391_ = type_16();
            }
            let _e2525 = phi_6391_;
            let _e2526 = select(_e2486, false, _e2488);
            if _e2526 {
                let _e2531 = local_47;
                let _e2534 = (_e2531.x / (_e2531.x - _e2512));
                let _e2548 = (_e2534 - ((_e2531.x + (_e2534 * (_e2520 + (_e2534 * (_e2510 + (_e2534 * _e2502)))))) / (_e2520 + (_e2534 * ((2f * _e2510) + ((3f * _e2534) * _e2502))))));
                let _e2550 = select(_e2548, 0f, (_e2548 < 0f));
                let _e2552 = select(_e2550, 1f, (_e2550 > 1f));
                let _e2569 = local_48;
                let _e2571 = (_e2569.y + ((_e2518 + ((_e2508 + (_e2500 * _e2552)) * _e2552)) * _e2552));
                let _e2573 = local_49;
                let _e2575 = (_e2573.z + ((_e2516 + ((_e2506 + (_e2498 * _e2552)) * _e2552)) * _e2552));
                let _e2577 = local_50;
                let _e2579 = (_e2577.w + ((_e2514 + ((_e2504 + (_e2496 * _e2552)) * _e2552)) * _e2552));
                let _e2583 = global_1.member.member_1[3u];
                let _e2586 = (0.11270166f * _e2552);
                let _e2592 = (_e2531.x + ((_e2520 + ((_e2510 + (_e2502 * _e2586)) * _e2586)) * _e2586));
                let _e2598 = (2f * _e554);
                let _e2599 = (_e422 * _e543);
                let _e2604 = (0.5f * _e2552);
                let _e2610 = (_e2531.x + ((_e2520 + ((_e2510 + (_e2502 * _e2604)) * _e2604)) * _e2604));
                let _e2621 = (0.88729835f * _e2552);
                let _e2627 = (_e2531.x + ((_e2520 + ((_e2510 + (_e2502 * _e2621)) * _e2621)) * _e2621));
                let _e2645 = ((_e2583 - _e2494.x) - ((((_e422 * (((_e2592 * (_e2598 - (_e2599 * _e2592))) / ((1f - (_e444 * _e2592)) * (1f - (_e445 * _e2592)))) + ((_e2627 * (_e2598 - (_e2599 * _e2627))) / ((1f - (_e444 * _e2627)) * (1f - (_e445 * _e2627)))))) * 5f) + ((_e422 * ((_e2610 * (_e2598 - (_e2599 * _e2610))) / ((1f - (_e444 * _e2610)) * (1f - (_e445 * _e2610))))) * 8f)) * ((_e2522 * _e2552) * 0.055555556f)));
                let _e2646 = cos(_e2645);
                let _e2647 = sin(_e2645);
                let _e2654 = (1f / sqrt((((_e2571 * _e2571) + (_e2575 * _e2575)) + (_e2579 * _e2579))));
                phi_6546_ = type_16(_e2492, vec4<f32>((((_e2646 * _e2571) - (_e2647 * _e2575)) * _e2654), (((_e2647 * _e2571) + (_e2646 * _e2575)) * _e2654), (_e2579 * _e2654), 0f));
            } else {
                phi_6546_ = _e2525;
            }
            let _e2667 = phi_6546_;
            let _e2668 = select(_e2488, true, _e2526);
            let _e2672 = select(select(select(_e2484, false, _e2488), false, _e2526), false, _e2668);
            if _e2672 {
                let _e2676 = local_51;
                phi_6562_ = type_16(_e2676, vec4<f32>(0f, 0f, 0f, -2f));
            } else {
                phi_6562_ = type_16();
            }
            let _e2679 = phi_6562_;
            let _e2680 = select(select(select(select(_e2482, false, _e2488), false, _e2526), false, _e2668), false, _e2672);
            if _e2680 {
                let _e2684 = local_52;
                phi_6570_ = type_16(_e2684, _e2490);
            } else {
                phi_6570_ = _e2667;
            }
            let _e2687 = phi_6570_;
            let _e2688 = select(select(_e2668, false, _e2672), true, _e2680);
            let _e2690 = select(select(select(select(select(select(_e2480, false, _e2488), false, _e2526), false, _e2668), false, _e2672), false, _e2680), false, _e2688);
            if _e2690 {
                let _e2692 = local_53;
                phi_6581_ = type_16(_e2692, vec4<f32>(0f, 0f, 0f, -1f));
            } else {
                phi_6581_ = _e2687;
            }
            let _e2695 = phi_6581_;
            if select(_e2688, true, _e2690) {
                phi_6586_ = _e2695;
            } else {
                phi_6586_ = _e2679;
            }
            let _e2698 = phi_6586_;
            global_7 = _e2698.member;
            global_8 = _e2698.member_1;
            break;
        }
    }
    return;
}

fn function_10() {
    var phi_16778_: bool;
    var phi_16797_: bool;
    var phi_16812_: bool;
    var phi_6737_: f32;
    var phi_6738_: f32;
    var phi_6739_: f32;
    var phi_6740_: bool;
    var phi_6741_: f32;
    var phi_6742_: bool;
    var phi_6747_: f32;
    var phi_6764_: bool;
    var phi_6770_: f32;
    var phi_6776_: f32;
    var phi_6838_: i32;
    var phi_6946_: vec3<f32>;
    var phi_6948_: vec3<f32>;
    var phi_6949_: bool;
    var phi_17694_: bool;
    var phi_17709_: bool;
    var phi_17728_: bool;
    var phi_17743_: bool;
    var phi_7110_: f32;
    var phi_7128_: f32;
    var phi_17776_: bool;
    var phi_17791_: bool;
    var phi_16868_: f32;
    var phi_7173_: vec3<f32>;
    var phi_7174_: vec3<f32>;
    var phi_7175_: vec3<f32>;
    var phi_18665_: bool;
    var phi_18680_: bool;
    var phi_18699_: bool;
    var phi_18714_: bool;
    var phi_7307_: f32;
    var phi_7325_: f32;
    var phi_18747_: bool;
    var phi_18762_: bool;
    var phi_17839_: f32;
    var phi_7370_: vec3<f32>;
    var phi_7382_: vec3<f32>;
    var phi_7383_: vec3<f32>;
    var phi_7384_: vec3<f32>;
    var phi_18783_: bool;
    var phi_18802_: bool;
    var phi_18817_: bool;
    var phi_7436_: f32;
    var phi_7437_: f32;
    var phi_7438_: f32;
    var phi_7439_: bool;
    var phi_7440_: f32;
    var phi_7441_: bool;
    var phi_7446_: f32;
    var phi_19005_: bool;
    var phi_19020_: bool;
    var phi_19065_: bool;
    var phi_19080_: bool;
    var phi_19050_: f32;
    var phi_19129_: bool;
    var phi_19144_: bool;
    var phi_19114_: f32;
    var phi_19193_: bool;
    var phi_19208_: bool;
    var phi_19178_: f32;
    var phi_19257_: bool;
    var phi_19272_: bool;
    var phi_19242_: f32;
    var phi_19321_: bool;
    var phi_19336_: bool;
    var phi_19306_: f32;
    var phi_19385_: bool;
    var phi_19400_: bool;
    var phi_19370_: f32;
    var phi_18990_: vec3<f32>;
    var phi_19552_: bool;
    var phi_19567_: bool;
    var phi_19592_: bool;
    var phi_19607_: bool;
    var phi_19632_: bool;
    var phi_19647_: bool;
    var phi_19524_: vec3<f32>;
    var phi_19526_: vec3<f32>;
    var phi_19527_: bool;
    var phi_19532_: vec3<f32>;
    var phi_19533_: bool;
    var phi_19795_: bool;
    var phi_19810_: bool;
    var phi_19835_: bool;
    var phi_19850_: bool;
    var phi_19875_: bool;
    var phi_19890_: bool;
    var phi_19767_: vec3<f32>;
    var phi_19769_: vec3<f32>;
    var phi_19770_: bool;
    var phi_19775_: vec3<f32>;
    var phi_19776_: bool;
    var phi_20038_: bool;
    var phi_20053_: bool;
    var phi_20078_: bool;
    var phi_20093_: bool;
    var phi_20118_: bool;
    var phi_20133_: bool;
    var phi_20010_: vec3<f32>;
    var phi_20012_: vec3<f32>;
    var phi_20013_: bool;
    var phi_20018_: vec3<f32>;
    var phi_20019_: bool;
    var phi_7474_: vec3<f32>;
    var phi_7490_: vec3<f32>;
    var phi_7491_: vec3<f32>;
    var phi_26069_: bool;
    var phi_7741_: vec3<f32>;
    var phi_7744_: vec2<f32>;
    var phi_7746_: u32;
    var phi_20170_: bool;
    var phi_7972_: u32;
    var phi_7973_: f32;
    var phi_7974_: f32;
    var phi_8007_: bool;
    var phi_8019_: bool;
    var phi_8021_: vec2<f32>;
    var phi_8024_: vec4<f32>;
    var phi_8026_: u32;
    var phi_8028_: vec4<f32>;
    var phi_8030_: vec4<f32>;
    var phi_8078_: bool;
    var phi_8079_: bool;
    var phi_8080_: bool;
    var phi_8096_: bool;
    var phi_8097_: bool;
    var phi_20185_: bool;
    var phi_8121_: bool;
    var phi_20200_: bool;
    var phi_8127_: f32;
    var phi_8128_: f32;
    var phi_20215_: bool;
    var phi_20230_: bool;
    var phi_8293_: bool;
    var phi_8306_: bool;
    var phi_8307_: bool;
    var phi_20245_: bool;
    var phi_8526_: vec4<f32>;
    var phi_8527_: vec4<f32>;
    var phi_8528_: bool;
    var phi_8529_: vec4<f32>;
    var phi_8530_: vec4<f32>;
    var phi_8531_: bool;
    var phi_8535_: vec4<f32>;
    var phi_8536_: vec4<f32>;
    var phi_8537_: bool;
    var phi_8538_: vec4<f32>;
    var phi_8539_: vec4<f32>;
    var phi_8540_: bool;
    var phi_8549_: bool;
    var phi_20260_: bool;
    var phi_20275_: bool;
    var phi_8567_: bool;
    var phi_8569_: bool;
    var phi_8570_: bool;
    var phi_8571_: bool;
    var phi_8572_: bool;
    var phi_8593_: bool;
    var phi_8594_: bool;
    var phi_8595_: bool;
    var phi_8596_: bool;
    var phi_8663_: vec4<f32>;
    var phi_8664_: f32;
    var phi_20290_: bool;
    var phi_20305_: bool;
    var phi_20320_: bool;
    var phi_20335_: bool;
    var phi_20350_: bool;
    var phi_20365_: bool;
    var phi_20380_: bool;
    var phi_20395_: bool;
    var phi_20410_: bool;
    var phi_8883_: vec2<f32>;
    var phi_20425_: bool;
    var phi_20440_: bool;
    var phi_20455_: bool;
    var phi_20470_: bool;
    var phi_8902_: vec2<f32>;
    var phi_20485_: bool;
    var phi_20500_: bool;
    var phi_20530_: bool;
    var phi_9152_: vec4<f32>;
    var phi_9153_: vec4<f32>;
    var phi_20515_: bool;
    var phi_9052_: vec4<f32>;
    var phi_9154_: vec4<f32>;
    var phi_20545_: bool;
    var phi_20560_: bool;
    var phi_20575_: bool;
    var phi_20590_: bool;
    var phi_20605_: bool;
    var phi_20620_: bool;
    var phi_9193_: vec2<f32>;
    var phi_20641_: bool;
    var phi_20662_: bool;
    var phi_9448_: vec2<f32>;
    var phi_9471_: vec2<f32>;
    var phi_20704_: bool;
    var phi_20719_: bool;
    var phi_9543_: bool;
    var phi_9556_: bool;
    var phi_9583_: vec4<f32>;
    var phi_9585_: vec4<f32>;
    var phi_9586_: bool;
    var phi_20734_: bool;
    var phi_20758_: bool;
    var phi_20773_: bool;
    var phi_20792_: bool;
    var phi_20807_: bool;
    var phi_9802_: f32;
    var phi_9820_: f32;
    var phi_20840_: bool;
    var phi_20855_: bool;
    var phi_9886_: vec4<f32>;
    var phi_9887_: vec4<f32>;
    var phi_9913_: vec4<f32>;
    var phi_9914_: vec4<f32>;
    var phi_9915_: vec4<f32>;
    var phi_9916_: bool;
    var phi_9917_: vec4<f32>;
    var phi_9918_: bool;
    var phi_9919_: bool;
    var phi_9927_: vec4<f32>;
    var phi_9928_: bool;
    var phi_9932_: vec4<f32>;
    var phi_9933_: bool;
    var phi_9934_: vec4<f32>;
    var phi_9935_: bool;
    var phi_9936_: bool;
    var phi_9944_: vec4<f32>;
    var phi_9945_: bool;
    var phi_9949_: vec4<f32>;
    var phi_9950_: bool;
    var phi_9951_: vec4<f32>;
    var phi_9952_: bool;
    var phi_9953_: bool;
    var phi_9954_: vec4<f32>;
    var phi_9955_: bool;
    var phi_9956_: bool;
    var phi_9957_: vec4<f32>;
    var phi_9958_: bool;
    var phi_9959_: bool;
    var phi_9960_: vec4<f32>;
    var phi_9961_: bool;
    var phi_9962_: bool;
    var phi_9963_: vec4<f32>;
    var phi_9964_: bool;
    var phi_9965_: bool;
    var phi_9974_: vec4<f32>;
    var phi_9984_: vec2<f32>;
    var phi_9985_: vec2<f32>;
    var phi_9986_: vec4<f32>;
    var phi_10008_: vec4<f32>;
    var phi_10009_: u32;
    var phi_10011_: vec4<f32>;
    var phi_10012_: u32;
    var phi_10013_: bool;
    var phi_10014_: bool;
    var phi_10015_: vec4<f32>;
    var phi_10016_: vec2<f32>;
    var phi_10019_: vec4<f32>;
    var phi_10020_: u32;
    var phi_10022_: bool;
    var phi_10023_: bool;
    var phi_10024_: bool;
    var phi_10026_: vec4<f32>;
    var phi_10027_: f32;
    var phi_10028_: f32;
    var phi_10029_: f32;
    var phi_10030_: f32;
    var phi_10031_: f32;
    var phi_10032_: f32;
    var phi_10033_: f32;
    var phi_10034_: f32;
    var phi_10035_: f32;
    var phi_10036_: f32;
    var phi_10037_: f32;
    var phi_10038_: f32;
    var phi_10039_: f32;
    var phi_10040_: f32;
    var phi_10041_: vec2<f32>;
    var phi_10044_: vec4<f32>;
    var phi_10045_: u32;
    var phi_10047_: vec4<f32>;
    var phi_10048_: vec4<f32>;
    var phi_10049_: bool;
    var phi_10050_: bool;
    var phi_10051_: bool;
    var phi_10052_: bool;
    var phi_10054_: vec4<f32>;
    var phi_10055_: f32;
    var phi_10056_: f32;
    var phi_10057_: f32;
    var phi_10058_: f32;
    var phi_10059_: f32;
    var phi_10060_: f32;
    var phi_10061_: f32;
    var phi_10062_: f32;
    var phi_10063_: f32;
    var phi_10064_: f32;
    var phi_10065_: f32;
    var phi_10066_: f32;
    var phi_10067_: f32;
    var phi_10068_: f32;
    var phi_10069_: vec2<f32>;
    var phi_8025_: vec4<f32>;
    var phi_8027_: u32;
    var phi_8031_: vec4<f32>;
    var phi_10071_: vec4<f32>;
    var phi_10072_: bool;
    var phi_10073_: bool;
    var phi_10074_: bool;
    var phi_10076_: bool;
    var phi_10077_: bool;
    var phi_26004_: bool;
    var phi_12394_: bool;
    var phi_12393_: bool;
    var phi_12392_: bool;
    var phi_12391_: bool;
    var phi_12390_: bool;
    var phi_12389_: vec4<f32>;
    var phi_12388_: vec4<f32>;
    var phi_12387_: vec2<f32>;
    var phi_12386_: f32;
    var phi_12385_: f32;
    var phi_12384_: f32;
    var phi_12383_: f32;
    var phi_12382_: f32;
    var phi_12381_: f32;
    var phi_12380_: f32;
    var phi_12379_: f32;
    var phi_12378_: f32;
    var phi_12377_: f32;
    var phi_12376_: f32;
    var phi_12375_: f32;
    var phi_12374_: f32;
    var phi_12373_: f32;
    var phi_10082_: type_16;
    var local_54: vec4<f32>;
    var local_55: vec4<f32>;
    var local_56: vec4<f32>;
    var local_57: vec4<f32>;
    var phi_10237_: type_16;
    var local_58: vec4<f32>;
    var phi_10253_: type_16;
    var local_59: vec4<f32>;
    var phi_10261_: type_16;
    var local_60: vec4<f32>;
    var phi_10272_: type_16;
    var phi_10277_: type_16;
    var phi_20876_: bool;
    var phi_20895_: bool;
    var phi_20910_: bool;
    var phi_10331_: f32;
    var phi_10332_: f32;
    var phi_10333_: f32;
    var phi_10334_: bool;
    var phi_10335_: f32;
    var phi_10336_: bool;
    var phi_10341_: f32;
    var phi_10358_: bool;
    var phi_10364_: f32;
    var phi_10370_: f32;
    var phi_10432_: i32;
    var phi_10540_: vec3<f32>;
    var phi_10542_: vec3<f32>;
    var phi_10543_: bool;
    var phi_21792_: bool;
    var phi_21807_: bool;
    var phi_21826_: bool;
    var phi_21841_: bool;
    var phi_10704_: f32;
    var phi_10722_: f32;
    var phi_21874_: bool;
    var phi_21889_: bool;
    var phi_20966_: f32;
    var phi_10767_: vec3<f32>;
    var phi_10768_: vec3<f32>;
    var phi_10769_: vec3<f32>;
    var phi_22763_: bool;
    var phi_22778_: bool;
    var phi_22797_: bool;
    var phi_22812_: bool;
    var phi_10901_: f32;
    var phi_10919_: f32;
    var phi_22845_: bool;
    var phi_22860_: bool;
    var phi_21937_: f32;
    var phi_10964_: vec3<f32>;
    var phi_10976_: vec3<f32>;
    var phi_10977_: vec3<f32>;
    var phi_10978_: vec3<f32>;
    var phi_22881_: bool;
    var phi_22900_: bool;
    var phi_22915_: bool;
    var phi_11030_: f32;
    var phi_11031_: f32;
    var phi_11032_: f32;
    var phi_11033_: bool;
    var phi_11034_: f32;
    var phi_11035_: bool;
    var phi_11040_: f32;
    var phi_23103_: bool;
    var phi_23118_: bool;
    var phi_23163_: bool;
    var phi_23178_: bool;
    var phi_23148_: f32;
    var phi_23227_: bool;
    var phi_23242_: bool;
    var phi_23212_: f32;
    var phi_23291_: bool;
    var phi_23306_: bool;
    var phi_23276_: f32;
    var phi_23355_: bool;
    var phi_23370_: bool;
    var phi_23340_: f32;
    var phi_23419_: bool;
    var phi_23434_: bool;
    var phi_23404_: f32;
    var phi_23483_: bool;
    var phi_23498_: bool;
    var phi_23468_: f32;
    var phi_23088_: vec3<f32>;
    var phi_23650_: bool;
    var phi_23665_: bool;
    var phi_23690_: bool;
    var phi_23705_: bool;
    var phi_23730_: bool;
    var phi_23745_: bool;
    var phi_23622_: vec3<f32>;
    var phi_23624_: vec3<f32>;
    var phi_23625_: bool;
    var phi_23630_: vec3<f32>;
    var phi_23631_: bool;
    var phi_23893_: bool;
    var phi_23908_: bool;
    var phi_23933_: bool;
    var phi_23948_: bool;
    var phi_23973_: bool;
    var phi_23988_: bool;
    var phi_23865_: vec3<f32>;
    var phi_23867_: vec3<f32>;
    var phi_23868_: bool;
    var phi_23873_: vec3<f32>;
    var phi_23874_: bool;
    var phi_24136_: bool;
    var phi_24151_: bool;
    var phi_24176_: bool;
    var phi_24191_: bool;
    var phi_24216_: bool;
    var phi_24231_: bool;
    var phi_24108_: vec3<f32>;
    var phi_24110_: vec3<f32>;
    var phi_24111_: bool;
    var phi_24116_: vec3<f32>;
    var phi_24117_: bool;
    var phi_11068_: vec3<f32>;
    var phi_11084_: vec3<f32>;
    var phi_11085_: vec3<f32>;
    var phi_26361_: bool;
    var phi_7742_: vec3<f32>;
    var phi_7745_: vec2<f32>;
    var phi_7747_: u32;
    var phi_26360_: bool;
    var local_61: vec3<f32>;
    var local_62: vec3<f32>;
    var local_63: vec3<f32>;
    var phi_11152_: vec3<f32>;
    var phi_11154_: vec3<f32>;
    var phi_11155_: bool;
    var phi_11156_: vec3<f32>;
    var phi_11157_: bool;

    switch bitcast<i32>(0u) {
        default: {
            let _e392 = global;
            let _e400 = select(0i, select(select(i32(_e392.x), i32(-2147483648), (_e392.x < -2147483600f)), 2147483647i, (_e392.x > 2147483500f)), (_e392.x == _e392.x));
            let _e408 = select(0i, select(select(i32(_e392.y), i32(-2147483648), (_e392.y < -2147483600f)), 2147483647i, (_e392.y > 2147483500f)), (_e392.y == _e392.y));
            let _e409 = vec2<i32>(_e400, _e408);
            let _e410 = textureLoad(global_2, _e409, 0u);
            let _e411 = textureLoad(global_3, _e409, 0u);
            let _e415 = global_1.member.member_4[2u];
            let _e420 = global_1.member.member_4[3u];
            let _e426 = global_1.member.member[0u];
            let _e431 = global_1.member.member[1u];
            let _e434 = (((2f * (_e392.x + _e415)) - _e426) / _e431);
            let _e435 = ((_e431 - (2f * (_e392.y + _e420))) / _e431);
            let _e437 = (_e411.w == 0f);
            if _e437 {
                let _e441 = global_1.member.member_3[3u];
                if (_e441 > 2.5f) {
                    phi_6747_ = (1f - _e410.w);
                } else {
                    if (_e410.x <= 0f) {
                        phi_6741_ = f32();
                        phi_6742_ = true;
                    } else {
                        if (_e441 < 0.5f) {
                            phi_6739_ = f32();
                            phi_6740_ = true;
                        } else {
                            let _e446 = (_e441 > 1.5f);
                            if _e446 {
                                phi_6738_ = f32();
                            } else {
                                let _e450 = global_1.member.member_4[0u];
                                if (_e450 > 0.5f) {
                                    phi_6737_ = 0f;
                                } else {
                                    let _e455 = global_1.member.member_3[0u];
                                    let _e456 = (15f + _e455);
                                    if (_e456 != _e456) {
                                        phi_16778_ = true;
                                    } else {
                                        phi_16778_ = (18f >= _e456);
                                    }
                                    let _e460 = phi_16778_;
                                    let _e461 = select(_e456, 18f, _e460);
                                    let _e464 = ((_e410.x - _e461) / (42f - _e461));
                                    if (_e464 != _e464) {
                                        phi_16797_ = true;
                                    } else {
                                        phi_16797_ = (0f >= _e464);
                                    }
                                    let _e468 = phi_16797_;
                                    let _e469 = select(_e464, 0f, _e468);
                                    if (_e469 != _e469) {
                                        phi_16812_ = true;
                                    } else {
                                        phi_16812_ = (1f <= _e469);
                                    }
                                    let _e473 = phi_16812_;
                                    let _e474 = select(_e469, 1f, _e473);
                                    phi_6737_ = ((_e474 * _e474) * (3f - (2f * _e474)));
                                }
                                let _e480 = phi_6737_;
                                phi_6738_ = _e480;
                            }
                            let _e482 = phi_6738_;
                            phi_6739_ = _e482;
                            phi_6740_ = _e446;
                        }
                        let _e484 = phi_6739_;
                        let _e486 = phi_6740_;
                        phi_6741_ = _e484;
                        phi_6742_ = _e486;
                    }
                    let _e488 = phi_6741_;
                    let _e490 = phi_6742_;
                    phi_6747_ = select(_e488, 1f, _e490);
                }
                let _e495 = phi_6747_;
                let _e496 = (_e495 > 0f);
                if _e496 {
                    if (_e411.x == 0f) {
                        phi_6764_ = (_e411.y != 0f);
                    } else {
                        phi_6764_ = true;
                    }
                    let _e504 = phi_6764_;
                    if _e504 {
                        phi_6770_ = (atan2(_e411.y, _e411.x) * 0.15915494f);
                    } else {
                        phi_6770_ = 0f;
                    }
                    let _e508 = phi_6770_;
                    if (_e508 < 0f) {
                        phi_6776_ = (_e508 + 1f);
                    } else {
                        phi_6776_ = _e508;
                    }
                    let _e512 = phi_6776_;
                    let _e514 = select(_e411.z, -1f, (_e411.z < -1f));
                    let _e520 = ((_e512 * 2048f) - 0.5f);
                    let _e521 = ((acos(select(_e514, 1f, (_e514 > 1f))) * 325.9493f) - 0.5f);
                    let _e522 = floor(_e520);
                    let _e523 = floor(_e521);
                    let _e530 = select(0i, select(select(i32(_e522), i32(-2147483648), (_e522 < -2147483600f)), 2147483647i, (_e522 > 2147483500f)), (_e522 == _e522));
                    let _e537 = select(0i, select(select(i32(_e523), i32(-2147483648), (_e523 < -2147483600f)), 2147483647i, (_e523 > 2147483500f)), (_e523 == _e523));
                    let _e539 = select(_e530, 2047i, (_e530 < 0i));
                    let _e541 = select(0i, _e537, (0i < _e537));
                    if (_e530 == 2047i) {
                        phi_6838_ = 0i;
                    } else {
                        phi_6838_ = (_e530 + 1i);
                    }
                    let _e545 = phi_6838_;
                    let _e546 = (_e537 + 1i);
                    let _e548 = select(_e546, 1023i, (1023i < _e546));
                    let _e549 = (_e520 - _e522);
                    let _e550 = (_e521 - _e523);
                    let _e552 = textureLoad(global_4, vec2<i32>(_e539, _e541), 0u);
                    let _e554 = textureLoad(global_4, vec2<i32>(_e545, _e541), 0u);
                    let _e556 = textureLoad(global_4, vec2<i32>(_e539, _e548), 0u);
                    let _e558 = textureLoad(global_4, vec2<i32>(_e545, _e548), 0u);
                    let _e565 = exp2(((_e552.w * 255f) - 32f));
                    let _e575 = exp2(((_e554.w * 255f) - 32f));
                    let _e579 = (1f - _e549);
                    let _e595 = exp2(((_e556.w * 255f) - 32f));
                    let _e605 = exp2(((_e558.w * 255f) - 32f));
                    let _e618 = (1f - _e550);
                    phi_6946_ = vec3<f32>((((((_e552.x * _e565) * _e579) + ((_e554.x * _e575) * _e549)) * _e618) + ((((_e556.x * _e595) * _e579) + ((_e558.x * _e605) * _e549)) * _e550)), (((((_e552.y * _e565) * _e579) + ((_e554.y * _e575) * _e549)) * _e618) + ((((_e556.y * _e595) * _e579) + ((_e558.y * _e605) * _e549)) * _e550)), (((((_e552.z * _e565) * _e579) + ((_e554.z * _e575) * _e549)) * _e618) + ((((_e556.z * _e595) * _e579) + ((_e558.z * _e605) * _e549)) * _e550)));
                } else {
                    phi_6946_ = vec3<f32>();
                }
                let _e630 = phi_6946_;
                phi_6948_ = _e630;
                phi_6949_ = !(_e496);
            } else {
                phi_6948_ = vec3<f32>();
                phi_6949_ = true;
            }
            let _e633 = phi_6948_;
            let _e635 = phi_6949_;
            let _e637 = select(_e633, vec3<f32>(0f, 0f, 0f), vec3(_e635));
            let _e641 = global_1.member.member[2u];
            let _e643 = ((2f * _e641) / _e431);
            let _e644 = (_e641 * _e641);
            let _e651 = (_e643 / sqrt((1f + (_e644 * ((_e434 * _e434) + (_e435 * _e435))))));
            let _e655 = global_1.member.member_3[3u];
            let _e656 = (_e655 > 2.5f);
            if _e656 {
                phi_7384_ = vec3<f32>(_e410.x, _e410.y, _e410.z);
            } else {
                if (_e655 > 0.5f) {
                    if (_e410.x > 0f) {
                        let _e663 = global_1.member.member_4[0u];
                        if (_e663 > 0.5f) {
                            let _e857 = global_1.member.member_3[0u];
                            let _e861 = global_1.member.member_1[0u];
                            if (_e410.x <= _e857) {
                                phi_16868_ = 0f;
                            } else {
                                let _e863 = sqrt(_e857);
                                let _e864 = (_e857 - 1f);
                                let _e868 = ((_e864 / (_e863 + 1f)) + (1f - _e861));
                                let _e871 = (((3f * _e868) * _e868) / _e863);
                                let _e872 = (3f * _e864);
                                let _e876 = ((_e410.x - _e857) / (sqrt(_e410.x) + _e863));
                                let _e880 = (_e876 * 0.092648365f);
                                let _e881 = (4f * _e871);
                                let _e882 = (_e864 * 6f);
                                let _e883 = (4f * _e863);
                                let _e891 = (3f * _e863);
                                let _e899 = (_e876 * 0.16412218f);
                                let _e916 = (_e876 * 0.046344984f);
                                let _e931 = (_e876 * 0.2631304f);
                                let _e949 = (_e876 * 0.01990066f);
                                let _e964 = (_e876 * 0.38743395f);
                                let _e982 = (_e876 * 0.0069746496f);
                                let _e997 = (_e876 * 0.52935356f);
                                let _e1015 = (_e876 * 0.0018291775f);
                                let _e1030 = (_e876 * 0.67614776f);
                                let _e1048 = (_e876 * 0.00030325298f);
                                let _e1063 = (_e876 * 0.8116848f);
                                let _e1081 = (_e876 * 0.000021282705f);
                                let _e1096 = (_e876 * 0.9191453f);
                                let _e1114 = (_e876 * 0.0000001488381f);
                                let _e1129 = (_e876 * 0.9841854f);
                                phi_16868_ = (((((17.651384f * _e857) * _e857) * _e857) * (((1.5f * _e876) * _e876) * ((((((((0.1894506f * (((0.018969808f * (_e881 + (_e880 * (_e882 + (_e880 * (_e883 + _e880)))))) / ((_e863 + _e880) * (_e871 + (_e880 * (_e872 + (_e880 * (_e891 + _e880))))))) + ((0.049197774f * (_e881 + (_e899 * (_e882 + (_e899 * (_e883 + _e899)))))) / ((_e863 + _e899) * (_e871 + (_e899 * (_e872 + (_e899 * (_e891 + _e899))))))))) + (0.1826034f * (((0.005979588f * (_e881 + (_e916 * (_e882 + (_e916 * (_e883 + _e916)))))) / ((_e863 + _e916) * (_e871 + (_e916 * (_e872 + (_e916 * (_e891 + _e916))))))) + ((0.10804841f * (_e881 + (_e931 * (_e882 + (_e931 * (_e883 + _e931)))))) / ((_e863 + _e931) * (_e871 + (_e931 * (_e872 + (_e931 * (_e891 + _e931)))))))))) + (0.1691565f * (((0.0014614337f * (_e881 + (_e949 * (_e882 + (_e949 * (_e883 + _e949)))))) / ((_e863 + _e949) * (_e871 + (_e949 * (_e872 + (_e949 * (_e891 + _e949))))))) + ((0.20590305f * (_e881 + (_e964 * (_e882 + (_e964 * (_e883 + _e964)))))) / ((_e863 + _e964) * (_e871 + (_e964 * (_e872 + (_e964 * (_e891 + _e964)))))))))) + (0.149596f * (((0.00025460718f * (_e881 + (_e982 * (_e882 + (_e982 * (_e883 + _e982)))))) / ((_e863 + _e982) * (_e871 + (_e982 * (_e872 + (_e982 * (_e891 + _e982))))))) + ((0.3463988f * (_e881 + (_e997 * (_e882 + (_e997 * (_e883 + _e997)))))) / ((_e863 + _e997) * (_e871 + (_e997 * (_e872 + (_e997 * (_e891 + _e997)))))))))) + (0.124629f * (((0.00002735855f * (_e881 + (_e1015 * (_e882 + (_e1015 * (_e883 + _e1015)))))) / ((_e863 + _e1015) * (_e871 + (_e1015 * (_e872 + (_e1015 * (_e891 + _e1015))))))) + ((0.520878f * (_e881 + (_e1030 * (_e882 + (_e1030 * (_e883 + _e1030)))))) / ((_e863 + _e1030) * (_e871 + (_e1030 * (_e872 + (_e1030 * (_e891 + _e1030)))))))))) + (0.09515851f * (((0.0000013688057f * (_e881 + (_e1048 * (_e882 + (_e1048 * (_e883 + _e1048)))))) / ((_e863 + _e1048) * (_e871 + (_e1048 * (_e872 + (_e1048 * (_e891 + _e1048))))))) + ((0.70628345f * (_e881 + (_e1063 * (_e882 + (_e1063 * (_e883 + _e1063)))))) / ((_e863 + _e1063) * (_e871 + (_e1063 * (_e872 + (_e1063 * (_e891 + _e1063)))))))))) + (0.06225352f * (((0.000000016344742f * (_e881 + (_e1081 * (_e882 + (_e1081 * (_e883 + _e1081)))))) / ((_e863 + _e1081) * (_e871 + (_e1081 * (_e872 + (_e1081 * (_e891 + _e1081))))))) + ((0.86890763f * (_e881 + (_e1096 * (_e882 + (_e1096 * (_e883 + _e1096)))))) / ((_e863 + _e1096) * (_e871 + (_e1096 * (_e872 + (_e1096 * (_e891 + _e1096)))))))))) + (0.02715246f * (((0.000000000004180134f * (_e881 + (_e1114 * (_e882 + (_e1114 * (_e883 + _e1114)))))) / ((_e863 + _e1114) * (_e871 + (_e1114 * (_e872 + (_e1114 * (_e891 + _e1114))))))) + ((0.9737815f * (_e881 + (_e1129 * (_e882 + (_e1129 * (_e883 + _e1129)))))) / ((_e863 + _e1129) * (_e871 + (_e1129 * (_e872 + (_e1129 * (_e891 + _e1129)))))))))))) / ((_e410.x * _e410.x) * (_e871 + (_e876 * (_e872 + (_e876 * (_e891 + _e876)))))));
                            }
                            let _e1160 = phi_16868_;
                            let _e1162 = (_e410.z * _e410.z);
                            phi_7173_ = vec3(((_e1160 * _e1162) * _e1162));
                        } else {
                            let _e668 = global_1.member.member_3[0u];
                            let _e669 = (_e668 / _e410.x);
                            let _e674 = (1f - sqrt(_e669));
                            if (_e674 != _e674) {
                                phi_17694_ = true;
                            } else {
                                phi_17694_ = (0f >= _e674);
                            }
                            let _e678 = phi_17694_;
                            let _e684 = global_1.member.member_1[1u];
                            let _e688 = global_1.member.member_1[2u];
                            let _e695 = global_1.member.member_1[3u];
                            let _e698 = ((_e684 * sin(_e688)) * cos((_e410.y - _e695)));
                            let _e700 = (_e684 * cos(_e688));
                            let _e705 = ((_e684 * _e684) + (_e410.x * (_e410.x - (2f * _e698))));
                            if (_e705 != _e705) {
                                phi_17709_ = true;
                            } else {
                                phi_17709_ = (0.0001f >= _e705);
                            }
                            let _e709 = phi_17709_;
                            let _e710 = select(_e705, 0.0001f, _e709);
                            let _e711 = (_e410.x - _e698);
                            let _e721 = ((_e651 * sqrt((_e710 * (1f + ((_e711 * _e711) / ((_e700 * _e700) + (0.095f * _e710))))))) / _e410.x);
                            let _e727 = global_1.member.member_1[0u];
                            let _e729 = (7.5f * ((_e668 * sqrt(_e668)) + _e727));
                            let _e733 = global_1.member.member[3u];
                            let _e736 = ((_e733 - _e410.w) / _e729);
                            let _e737 = floor(_e736);
                            let _e738 = (_e736 - _e737);
                            let _e740 = ((2f * _e738) - 0.5f);
                            if (_e740 != _e740) {
                                phi_17728_ = true;
                            } else {
                                phi_17728_ = (0f >= _e740);
                            }
                            let _e744 = phi_17728_;
                            let _e745 = select(_e740, 0f, _e744);
                            if (_e745 != _e745) {
                                phi_17743_ = true;
                            } else {
                                phi_17743_ = (1f <= _e745);
                            }
                            let _e749 = phi_17743_;
                            let _e750 = select(_e745, 1f, _e749);
                            let _e754 = ((_e750 * _e750) * (3f - (2f * _e750)));
                            let _e758 = (_e729 / ((_e410.x * sqrt(_e410.x)) + _e727));
                            let _e760 = log((_e410.x / _e668));
                            let _e765 = ((_e410.y - (6.2831855f * floor((_e410.y * 0.15915494f)))) * 0.15915494f);
                            if (_e754 < 1f) {
                                let _e767 = (_e737 * 0.618034f);
                                let _e777 = global_1.member.member_4[1u];
                                let _e778 = function_4((_e760 + (2.7f * (_e767 - floor(_e767)))), _e765, (_e738 * _e758), _e721, _e777);
                                phi_7110_ = ((1f - _e754) * _e778);
                            } else {
                                phi_7110_ = 0f;
                            }
                            let _e781 = phi_7110_;
                            if (_e754 > 0f) {
                                let _e784 = ((_e737 + 1f) * 0.618034f);
                                let _e794 = global_1.member.member_4[1u];
                                let _e795 = function_4((_e760 + (2.7f * (_e784 - floor(_e784)))), _e765, ((_e738 - 1f) * _e758), _e721, _e794);
                                phi_7128_ = (_e781 + (_e754 * _e795));
                            } else {
                                phi_7128_ = _e781;
                            }
                            let _e799 = phi_7128_;
                            let _e805 = (_e799 / sqrt((1f - ((2f * _e754) * (1f - _e754)))));
                            let _e808 = (_e410.x / (5.5f + (1.16f * _e668)));
                            let _e809 = (_e808 * _e808);
                            let _e810 = (_e809 * _e809);
                            let _e818 = global_1.member.member_3[1u];
                            let _e821 = (5f * (1f - (_e410.x / _e818)));
                            if (_e821 != _e821) {
                                phi_17776_ = true;
                            } else {
                                phi_17776_ = (0f >= _e821);
                            }
                            let _e825 = phi_17776_;
                            let _e826 = select(_e821, 0f, _e825);
                            if (_e826 != _e826) {
                                phi_17791_ = true;
                            } else {
                                phi_17791_ = (1f <= _e826);
                            }
                            let _e830 = phi_17791_;
                            let _e831 = select(_e826, 1f, _e830);
                            let _e845 = exp2((2.85f * _e805));
                            let _e851 = function_2(((_e410.z * sqrt(sqrt(((((17.651384f * _e669) * _e669) * _e669) * select(_e674, 0f, _e678))))) * (1.02f + (0.09f * _e805))));
                            phi_7173_ = (_e851 * ((0.36f + ((1.51f * _e845) / (1f + (0.095f * _e845)))) * ((0.035f + (0.965f / (1f + (_e810 * _e810)))) * ((_e831 * _e831) * (3f - (2f * _e831))))));
                        }
                        let _e1167 = phi_7173_;
                        phi_7174_ = _e1167;
                    } else {
                        phi_7174_ = vec3<f32>(0f, 0f, 0f);
                    }
                    let _e1169 = phi_7174_;
                    phi_7175_ = _e1169;
                } else {
                    phi_7175_ = vec3<f32>(0f, 0f, 0f);
                }
                let _e1171 = phi_7175_;
                if (_e411.w > 0f) {
                    if (_e655 > 1.5f) {
                        let _e1178 = global_1.member.member_4[0u];
                        if (_e1178 > 0.5f) {
                            let _e1371 = global_1.member.member_3[0u];
                            let _e1375 = global_1.member.member_1[0u];
                            if (_e411.x <= _e1371) {
                                phi_17839_ = 0f;
                            } else {
                                let _e1377 = sqrt(_e1371);
                                let _e1378 = (_e1371 - 1f);
                                let _e1382 = ((_e1378 / (_e1377 + 1f)) + (1f - _e1375));
                                let _e1385 = (((3f * _e1382) * _e1382) / _e1377);
                                let _e1386 = (3f * _e1378);
                                let _e1390 = ((_e411.x - _e1371) / (sqrt(_e411.x) + _e1377));
                                let _e1394 = (_e1390 * 0.092648365f);
                                let _e1395 = (4f * _e1385);
                                let _e1396 = (_e1378 * 6f);
                                let _e1397 = (4f * _e1377);
                                let _e1405 = (3f * _e1377);
                                let _e1413 = (_e1390 * 0.16412218f);
                                let _e1430 = (_e1390 * 0.046344984f);
                                let _e1445 = (_e1390 * 0.2631304f);
                                let _e1463 = (_e1390 * 0.01990066f);
                                let _e1478 = (_e1390 * 0.38743395f);
                                let _e1496 = (_e1390 * 0.0069746496f);
                                let _e1511 = (_e1390 * 0.52935356f);
                                let _e1529 = (_e1390 * 0.0018291775f);
                                let _e1544 = (_e1390 * 0.67614776f);
                                let _e1562 = (_e1390 * 0.00030325298f);
                                let _e1577 = (_e1390 * 0.8116848f);
                                let _e1595 = (_e1390 * 0.000021282705f);
                                let _e1610 = (_e1390 * 0.9191453f);
                                let _e1628 = (_e1390 * 0.0000001488381f);
                                let _e1643 = (_e1390 * 0.9841854f);
                                phi_17839_ = (((((17.651384f * _e1371) * _e1371) * _e1371) * (((1.5f * _e1390) * _e1390) * ((((((((0.1894506f * (((0.018969808f * (_e1395 + (_e1394 * (_e1396 + (_e1394 * (_e1397 + _e1394)))))) / ((_e1377 + _e1394) * (_e1385 + (_e1394 * (_e1386 + (_e1394 * (_e1405 + _e1394))))))) + ((0.049197774f * (_e1395 + (_e1413 * (_e1396 + (_e1413 * (_e1397 + _e1413)))))) / ((_e1377 + _e1413) * (_e1385 + (_e1413 * (_e1386 + (_e1413 * (_e1405 + _e1413))))))))) + (0.1826034f * (((0.005979588f * (_e1395 + (_e1430 * (_e1396 + (_e1430 * (_e1397 + _e1430)))))) / ((_e1377 + _e1430) * (_e1385 + (_e1430 * (_e1386 + (_e1430 * (_e1405 + _e1430))))))) + ((0.10804841f * (_e1395 + (_e1445 * (_e1396 + (_e1445 * (_e1397 + _e1445)))))) / ((_e1377 + _e1445) * (_e1385 + (_e1445 * (_e1386 + (_e1445 * (_e1405 + _e1445)))))))))) + (0.1691565f * (((0.0014614337f * (_e1395 + (_e1463 * (_e1396 + (_e1463 * (_e1397 + _e1463)))))) / ((_e1377 + _e1463) * (_e1385 + (_e1463 * (_e1386 + (_e1463 * (_e1405 + _e1463))))))) + ((0.20590305f * (_e1395 + (_e1478 * (_e1396 + (_e1478 * (_e1397 + _e1478)))))) / ((_e1377 + _e1478) * (_e1385 + (_e1478 * (_e1386 + (_e1478 * (_e1405 + _e1478)))))))))) + (0.149596f * (((0.00025460718f * (_e1395 + (_e1496 * (_e1396 + (_e1496 * (_e1397 + _e1496)))))) / ((_e1377 + _e1496) * (_e1385 + (_e1496 * (_e1386 + (_e1496 * (_e1405 + _e1496))))))) + ((0.3463988f * (_e1395 + (_e1511 * (_e1396 + (_e1511 * (_e1397 + _e1511)))))) / ((_e1377 + _e1511) * (_e1385 + (_e1511 * (_e1386 + (_e1511 * (_e1405 + _e1511)))))))))) + (0.124629f * (((0.00002735855f * (_e1395 + (_e1529 * (_e1396 + (_e1529 * (_e1397 + _e1529)))))) / ((_e1377 + _e1529) * (_e1385 + (_e1529 * (_e1386 + (_e1529 * (_e1405 + _e1529))))))) + ((0.520878f * (_e1395 + (_e1544 * (_e1396 + (_e1544 * (_e1397 + _e1544)))))) / ((_e1377 + _e1544) * (_e1385 + (_e1544 * (_e1386 + (_e1544 * (_e1405 + _e1544)))))))))) + (0.09515851f * (((0.0000013688057f * (_e1395 + (_e1562 * (_e1396 + (_e1562 * (_e1397 + _e1562)))))) / ((_e1377 + _e1562) * (_e1385 + (_e1562 * (_e1386 + (_e1562 * (_e1405 + _e1562))))))) + ((0.70628345f * (_e1395 + (_e1577 * (_e1396 + (_e1577 * (_e1397 + _e1577)))))) / ((_e1377 + _e1577) * (_e1385 + (_e1577 * (_e1386 + (_e1577 * (_e1405 + _e1577)))))))))) + (0.06225352f * (((0.000000016344742f * (_e1395 + (_e1595 * (_e1396 + (_e1595 * (_e1397 + _e1595)))))) / ((_e1377 + _e1595) * (_e1385 + (_e1595 * (_e1386 + (_e1595 * (_e1405 + _e1595))))))) + ((0.86890763f * (_e1395 + (_e1610 * (_e1396 + (_e1610 * (_e1397 + _e1610)))))) / ((_e1377 + _e1610) * (_e1385 + (_e1610 * (_e1386 + (_e1610 * (_e1405 + _e1610)))))))))) + (0.02715246f * (((0.000000000004180134f * (_e1395 + (_e1628 * (_e1396 + (_e1628 * (_e1397 + _e1628)))))) / ((_e1377 + _e1628) * (_e1385 + (_e1628 * (_e1386 + (_e1628 * (_e1405 + _e1628))))))) + ((0.9737815f * (_e1395 + (_e1643 * (_e1396 + (_e1643 * (_e1397 + _e1643)))))) / ((_e1377 + _e1643) * (_e1385 + (_e1643 * (_e1386 + (_e1643 * (_e1405 + _e1643)))))))))))) / ((_e411.x * _e411.x) * (_e1385 + (_e1390 * (_e1386 + (_e1390 * (_e1405 + _e1390)))))));
                            }
                            let _e1674 = phi_17839_;
                            let _e1676 = (_e411.z * _e411.z);
                            phi_7370_ = vec3(((_e1674 * _e1676) * _e1676));
                        } else {
                            let _e1183 = global_1.member.member_3[0u];
                            let _e1184 = (_e1183 / _e411.x);
                            let _e1189 = (1f - sqrt(_e1184));
                            if (_e1189 != _e1189) {
                                phi_18665_ = true;
                            } else {
                                phi_18665_ = (0f >= _e1189);
                            }
                            let _e1193 = phi_18665_;
                            let _e1199 = global_1.member.member_1[1u];
                            let _e1203 = global_1.member.member_1[2u];
                            let _e1210 = global_1.member.member_1[3u];
                            let _e1213 = ((_e1199 * sin(_e1203)) * cos((_e411.y - _e1210)));
                            let _e1215 = (_e1199 * cos(_e1203));
                            let _e1220 = ((_e1199 * _e1199) + (_e411.x * (_e411.x - (2f * _e1213))));
                            if (_e1220 != _e1220) {
                                phi_18680_ = true;
                            } else {
                                phi_18680_ = (0.0001f >= _e1220);
                            }
                            let _e1224 = phi_18680_;
                            let _e1225 = select(_e1220, 0.0001f, _e1224);
                            let _e1226 = (_e411.x - _e1213);
                            let _e1236 = ((_e651 * sqrt((_e1225 * (1f + ((_e1226 * _e1226) / ((_e1215 * _e1215) + (0.095f * _e1225))))))) / _e411.x);
                            let _e1242 = global_1.member.member_1[0u];
                            let _e1244 = (7.5f * ((_e1183 * sqrt(_e1183)) + _e1242));
                            let _e1248 = global_1.member.member[3u];
                            let _e1250 = ((_e1248 - _e411.w) / _e1244);
                            let _e1251 = floor(_e1250);
                            let _e1252 = (_e1250 - _e1251);
                            let _e1254 = ((2f * _e1252) - 0.5f);
                            if (_e1254 != _e1254) {
                                phi_18699_ = true;
                            } else {
                                phi_18699_ = (0f >= _e1254);
                            }
                            let _e1258 = phi_18699_;
                            let _e1259 = select(_e1254, 0f, _e1258);
                            if (_e1259 != _e1259) {
                                phi_18714_ = true;
                            } else {
                                phi_18714_ = (1f <= _e1259);
                            }
                            let _e1263 = phi_18714_;
                            let _e1264 = select(_e1259, 1f, _e1263);
                            let _e1268 = ((_e1264 * _e1264) * (3f - (2f * _e1264)));
                            let _e1272 = (_e1244 / ((_e411.x * sqrt(_e411.x)) + _e1242));
                            let _e1274 = log((_e411.x / _e1183));
                            let _e1279 = ((_e411.y - (6.2831855f * floor((_e411.y * 0.15915494f)))) * 0.15915494f);
                            if (_e1268 < 1f) {
                                let _e1281 = (_e1251 * 0.618034f);
                                let _e1291 = global_1.member.member_4[1u];
                                let _e1292 = function_4((_e1274 + (2.7f * (_e1281 - floor(_e1281)))), _e1279, (_e1252 * _e1272), _e1236, _e1291);
                                phi_7307_ = ((1f - _e1268) * _e1292);
                            } else {
                                phi_7307_ = 0f;
                            }
                            let _e1295 = phi_7307_;
                            if (_e1268 > 0f) {
                                let _e1298 = ((_e1251 + 1f) * 0.618034f);
                                let _e1308 = global_1.member.member_4[1u];
                                let _e1309 = function_4((_e1274 + (2.7f * (_e1298 - floor(_e1298)))), _e1279, ((_e1252 - 1f) * _e1272), _e1236, _e1308);
                                phi_7325_ = (_e1295 + (_e1268 * _e1309));
                            } else {
                                phi_7325_ = _e1295;
                            }
                            let _e1313 = phi_7325_;
                            let _e1319 = (_e1313 / sqrt((1f - ((2f * _e1268) * (1f - _e1268)))));
                            let _e1322 = (_e411.x / (5.5f + (1.16f * _e1183)));
                            let _e1323 = (_e1322 * _e1322);
                            let _e1324 = (_e1323 * _e1323);
                            let _e1332 = global_1.member.member_3[1u];
                            let _e1335 = (5f * (1f - (_e411.x / _e1332)));
                            if (_e1335 != _e1335) {
                                phi_18747_ = true;
                            } else {
                                phi_18747_ = (0f >= _e1335);
                            }
                            let _e1339 = phi_18747_;
                            let _e1340 = select(_e1335, 0f, _e1339);
                            if (_e1340 != _e1340) {
                                phi_18762_ = true;
                            } else {
                                phi_18762_ = (1f <= _e1340);
                            }
                            let _e1344 = phi_18762_;
                            let _e1345 = select(_e1340, 1f, _e1344);
                            let _e1359 = exp2((2.85f * _e1319));
                            let _e1365 = function_2(((_e411.z * sqrt(sqrt(((((17.651384f * _e1184) * _e1184) * _e1184) * select(_e1189, 0f, _e1193))))) * (1.02f + (0.09f * _e1319))));
                            phi_7370_ = (_e1365 * ((0.36f + ((1.51f * _e1359) / (1f + (0.095f * _e1359)))) * ((0.035f + (0.965f / (1f + (_e1324 * _e1324)))) * ((_e1345 * _e1345) * (3f - (2f * _e1345))))));
                        }
                        let _e1681 = phi_7370_;
                        phi_7382_ = (_e1171 + _e1681);
                    } else {
                        phi_7382_ = _e1171;
                    }
                    let _e1684 = phi_7382_;
                    phi_7383_ = _e1684;
                } else {
                    phi_7383_ = _e1171;
                }
                let _e1686 = phi_7383_;
                phi_7384_ = _e1686;
            }
            let _e1692 = phi_7384_;
            if _e437 {
                if _e656 {
                    phi_7446_ = (1f - _e410.w);
                } else {
                    if (_e410.x <= 0f) {
                        phi_7440_ = f32();
                        phi_7441_ = true;
                    } else {
                        if (_e655 < 0.5f) {
                            phi_7438_ = f32();
                            phi_7439_ = true;
                        } else {
                            let _e1696 = (_e655 > 1.5f);
                            if _e1696 {
                                phi_7437_ = f32();
                            } else {
                                let _e1700 = global_1.member.member_4[0u];
                                if (_e1700 > 0.5f) {
                                    phi_7436_ = 0f;
                                } else {
                                    let _e1705 = global_1.member.member_3[0u];
                                    let _e1706 = (15f + _e1705);
                                    if (_e1706 != _e1706) {
                                        phi_18783_ = true;
                                    } else {
                                        phi_18783_ = (18f >= _e1706);
                                    }
                                    let _e1710 = phi_18783_;
                                    let _e1711 = select(_e1706, 18f, _e1710);
                                    let _e1714 = ((_e410.x - _e1711) / (42f - _e1711));
                                    if (_e1714 != _e1714) {
                                        phi_18802_ = true;
                                    } else {
                                        phi_18802_ = (0f >= _e1714);
                                    }
                                    let _e1718 = phi_18802_;
                                    let _e1719 = select(_e1714, 0f, _e1718);
                                    if (_e1719 != _e1719) {
                                        phi_18817_ = true;
                                    } else {
                                        phi_18817_ = (1f <= _e1719);
                                    }
                                    let _e1723 = phi_18817_;
                                    let _e1724 = select(_e1719, 1f, _e1723);
                                    phi_7436_ = ((_e1724 * _e1724) * (3f - (2f * _e1724)));
                                }
                                let _e1730 = phi_7436_;
                                phi_7437_ = _e1730;
                            }
                            let _e1732 = phi_7437_;
                            phi_7438_ = _e1732;
                            phi_7439_ = _e1696;
                        }
                        let _e1734 = phi_7438_;
                        let _e1736 = phi_7439_;
                        phi_7440_ = _e1734;
                        phi_7441_ = _e1736;
                    }
                    let _e1738 = phi_7440_;
                    let _e1740 = phi_7441_;
                    phi_7446_ = select(_e1738, 1f, _e1740);
                }
                let _e1745 = phi_7446_;
                if (_e1745 > 0f) {
                    let _e1750 = global_1.member.member_4[0u];
                    if (_e1750 <= 0.5f) {
                        let _e1759 = (((0.042f * _e411.x) + (0.247f * _e411.y)) + (0.968f * _e411.z));
                        let _e1764 = (0.245f + (0.39f * exp2(((-68f * _e1759) * _e1759))));
                        let _e1767 = ((0.38f - abs(_e1759)) * 9f);
                        if (_e1767 != _e1767) {
                            phi_19005_ = true;
                        } else {
                            phi_19005_ = (0f >= _e1767);
                        }
                        let _e1771 = phi_19005_;
                        let _e1772 = select(_e1767, 0f, _e1771);
                        if (_e1772 != _e1772) {
                            phi_19020_ = true;
                        } else {
                            phi_19020_ = (1f <= _e1772);
                        }
                        let _e1776 = phi_19020_;
                        let _e1777 = select(_e1772, 1f, _e1776);
                        let _e1781 = ((_e1777 * _e1777) * (3f - (2f * _e1777)));
                        if (_e1781 <= 0f) {
                            phi_18990_ = vec3<f32>(0f, 0f, 0f);
                        } else {
                            let _e1792 = (atan2(((0.969f * _e411.y) - (0.247f * _e411.z)), (((0.9991f * _e411.x) - (0.0104f * _e411.y)) - (0.0407f * _e411.z))) * 0.15915494f);
                            let _e1794 = (_e1792 + (0.12f * _e1759));
                            let _e1796 = (1.32f - (_e651 * 16.5f));
                            if (_e1796 != _e1796) {
                                phi_19065_ = true;
                            } else {
                                phi_19065_ = (0f >= _e1796);
                            }
                            let _e1800 = phi_19065_;
                            let _e1801 = select(_e1796, 0f, _e1800);
                            if (_e1801 != _e1801) {
                                phi_19080_ = true;
                            } else {
                                phi_19080_ = (1f <= _e1801);
                            }
                            let _e1805 = phi_19080_;
                            let _e1806 = select(_e1801, 1f, _e1805);
                            let _e1810 = ((_e1806 * _e1806) * (3f - (2f * _e1806)));
                            if (_e1810 <= 0f) {
                                phi_19050_ = 0f;
                            } else {
                                let _e1817 = function_1(((_e1759 * 11f) + 13.690001f), ((_e1794 - floor(_e1794)) * 37f), 37f);
                                phi_19050_ = (_e1810 * (_e1817 - 0.5f));
                            }
                            let _e1821 = phi_19050_;
                            let _e1823 = (_e1759 + (0.084f * _e1821));
                            let _e1825 = (_e1792 - (0.16f * _e1823));
                            let _e1827 = (1.32f - (_e651 * 43.5f));
                            if (_e1827 != _e1827) {
                                phi_19129_ = true;
                            } else {
                                phi_19129_ = (0f >= _e1827);
                            }
                            let _e1831 = phi_19129_;
                            let _e1832 = select(_e1827, 0f, _e1831);
                            if (_e1832 != _e1832) {
                                phi_19144_ = true;
                            } else {
                                phi_19144_ = (1f <= _e1832);
                            }
                            let _e1836 = phi_19144_;
                            let _e1837 = select(_e1832, 1f, _e1836);
                            let _e1841 = ((_e1837 * _e1837) * (3f - (2f * _e1837)));
                            if (_e1841 <= 0f) {
                                phi_19114_ = 0f;
                            } else {
                                let _e1848 = function_1(((_e1823 * 29f) + 34.41f), ((_e1825 - floor(_e1825)) * 93f), 93f);
                                phi_19114_ = (_e1841 * (_e1848 - 0.5f));
                            }
                            let _e1852 = phi_19114_;
                            let _e1854 = (_e1823 + (0.032f * _e1852));
                            let _e1856 = (_e1792 + (0.007f * _e1852));
                            let _e1858 = (_e1856 + (0.1f * _e1823));
                            let _e1860 = (1.32f - (_e651 * 114f));
                            if (_e1860 != _e1860) {
                                phi_19193_ = true;
                            } else {
                                phi_19193_ = (0f >= _e1860);
                            }
                            let _e1864 = phi_19193_;
                            let _e1865 = select(_e1860, 0f, _e1864);
                            if (_e1865 != _e1865) {
                                phi_19208_ = true;
                            } else {
                                phi_19208_ = (1f <= _e1865);
                            }
                            let _e1869 = phi_19208_;
                            let _e1870 = select(_e1865, 1f, _e1869);
                            let _e1874 = ((_e1870 * _e1870) * (3f - (2f * _e1870)));
                            if (_e1874 <= 0f) {
                                phi_19178_ = 0f;
                            } else {
                                let _e1881 = function_1(((_e1854 * 76f) + 66.23f), ((_e1858 - floor(_e1858)) * 179f), 179f);
                                phi_19178_ = (_e1874 * (_e1881 - 0.5f));
                            }
                            let _e1885 = phi_19178_;
                            let _e1887 = (_e1854 + (0.012f * _e1885));
                            let _e1889 = (_e1856 - (0.18f * _e1854));
                            let _e1891 = (1.32f - (_e651 * 258f));
                            if (_e1891 != _e1891) {
                                phi_19257_ = true;
                            } else {
                                phi_19257_ = (0f >= _e1891);
                            }
                            let _e1895 = phi_19257_;
                            let _e1896 = select(_e1891, 0f, _e1895);
                            if (_e1896 != _e1896) {
                                phi_19272_ = true;
                            } else {
                                phi_19272_ = (1f <= _e1896);
                            }
                            let _e1900 = phi_19272_;
                            let _e1901 = select(_e1896, 1f, _e1900);
                            let _e1905 = ((_e1901 * _e1901) * (3f - (2f * _e1901)));
                            if (_e1905 <= 0f) {
                                phi_19242_ = 0f;
                            } else {
                                let _e1912 = function_1(((_e1887 * 172f) + 159.47f), ((_e1889 - floor(_e1889)) * 431f), 431f);
                                phi_19242_ = (_e1905 * (_e1912 - 0.5f));
                            }
                            let _e1916 = phi_19242_;
                            let _e1920 = (1.32f - (_e651 * 571.5f));
                            if (_e1920 != _e1920) {
                                phi_19321_ = true;
                            } else {
                                phi_19321_ = (0f >= _e1920);
                            }
                            let _e1924 = phi_19321_;
                            let _e1925 = select(_e1920, 0f, _e1924);
                            if (_e1925 != _e1925) {
                                phi_19336_ = true;
                            } else {
                                phi_19336_ = (1f <= _e1925);
                            }
                            let _e1929 = phi_19336_;
                            let _e1930 = select(_e1925, 1f, _e1929);
                            let _e1934 = ((_e1930 * _e1930) * (3f - (2f * _e1930)));
                            if (_e1934 <= 0f) {
                                phi_19306_ = 0f;
                            } else {
                                let _e1941 = function_1((((_e1887 + (0.004f * _e1916)) * 381f) + 368.89f), ((_e1856 - floor(_e1856)) * 997f), 997f);
                                phi_19306_ = (_e1934 * (_e1941 - 0.5f));
                            }
                            let _e1945 = phi_19306_;
                            let _e1947 = (_e1856 + (0.11f * _e1887));
                            let _e1949 = (1.32f - (_e651 * 1189.5f));
                            if (_e1949 != _e1949) {
                                phi_19385_ = true;
                            } else {
                                phi_19385_ = (0f >= _e1949);
                            }
                            let _e1953 = phi_19385_;
                            let _e1954 = select(_e1949, 0f, _e1953);
                            if (_e1954 != _e1954) {
                                phi_19400_ = true;
                            } else {
                                phi_19400_ = (1f <= _e1954);
                            }
                            let _e1958 = phi_19400_;
                            let _e1959 = select(_e1954, 1f, _e1958);
                            let _e1963 = ((_e1959 * _e1959) * (3f - (2f * _e1959)));
                            if (_e1963 <= 0f) {
                                phi_19370_ = 0f;
                            } else {
                                let _e1970 = function_1(((_e1887 * 793f) + 1051.91f), ((_e1947 - floor(_e1947)) * 2843f), 2843f);
                                phi_19370_ = (_e1963 * (_e1970 - 0.5f));
                            }
                            let _e1974 = phi_19370_;
                            let _e1994 = ((((1.65f * _e1885) + (1.35f * _e1916)) + (0.98f * _e1945)) + (0.71f * _e1974));
                            let _e1998 = ((_e1887 + (0.005f * _e1916)) + (0.002f * _e1945));
                            let _e2003 = (((_e1998 - 0.046f) + (0.092f * _e1821)) + (0.039f * _e1852));
                            let _e2017 = exp2((_e1994 - (((2.8f + _e1994) * exp2(((-2450f * _e1998) * _e1998))) + ((1.3f - (1.8f * _e1852)) * exp2(((-6150f * _e2003) * _e2003))))));
                            let _e2019 = ((0.029f * exp2(((((-99f * _e1854) * _e1854) + (1.9f * _e1852)) + (1.4f * _e1821)))) * _e2017);
                            let _e2023 = ((0.009f * exp2(((((-28f * _e1823) * _e1823) + (1.65f * _e1821)) + _e1852))) * (0.48f + (0.52f * _e2017)));
                            phi_18990_ = vec3<f32>((((0.84f * _e2019) + (0.49f * _e2023)) * _e1781), (((0.91f * _e2019) + (0.65f * _e2023)) * _e1781), ((_e2019 + _e2023) * _e1781));
                        }
                        let _e2036 = phi_18990_;
                        let _e2043 = abs(_e411.x);
                        let _e2045 = ((_e2043 - 0.23f) * 5f);
                        if (_e2045 != _e2045) {
                            phi_19552_ = true;
                        } else {
                            phi_19552_ = (0f >= _e2045);
                        }
                        let _e2049 = phi_19552_;
                        let _e2050 = select(_e2045, 0f, _e2049);
                        if (_e2050 != _e2050) {
                            phi_19567_ = true;
                        } else {
                            phi_19567_ = (1f <= _e2050);
                        }
                        let _e2054 = phi_19567_;
                        let _e2055 = select(_e2050, 1f, _e2054);
                        let _e2059 = ((_e2055 * _e2055) * (3f - (2f * _e2055)));
                        if (_e2059 <= 0f) {
                            phi_19532_ = vec3<f32>();
                            phi_19533_ = true;
                        } else {
                            let _e2064 = ((_e411.y * 89f) + select(-141f, 141f, (_e411.x > 0f)));
                            let _e2066 = ((_e411.z * 89f) + 1691f);
                            let _e2067 = floor(_e2064);
                            let _e2068 = floor(_e2066);
                            let _e2069 = function_(_e2067, _e2068);
                            let _e2071 = ((_e1764 - _e2069) * 16f);
                            if (_e2071 != _e2071) {
                                phi_19592_ = true;
                            } else {
                                phi_19592_ = (0f >= _e2071);
                            }
                            let _e2075 = phi_19592_;
                            let _e2076 = select(_e2071, 0f, _e2075);
                            if (_e2076 != _e2076) {
                                phi_19607_ = true;
                            } else {
                                phi_19607_ = (1f <= _e2076);
                            }
                            let _e2080 = phi_19607_;
                            let _e2081 = select(_e2076, 1f, _e2080);
                            let _e2085 = ((_e2081 * _e2081) * (3f - (2f * _e2081)));
                            if (_e2085 <= 0f) {
                                phi_19526_ = vec3<f32>();
                                phi_19527_ = true;
                            } else {
                                let _e2089 = function_((_e2067 + 31f), (_e2068 - 97f));
                                let _e2090 = (_e2089 * _e2089);
                                let _e2092 = ((_e2090 * _e2090) * _e2090);
                                let _e2094 = (0.00039f + (0.00054f * _e2092));
                                let _e2096 = (0.0015f + (0.00145f * _e2092));
                                let _e2097 = (_e2096 * 89f);
                                let _e2099 = (1f - (_e2096 * 178f));
                                let _e2103 = function_((_e2067 + 73f), _e2068);
                                let _e2105 = (((_e2064 - _e2067) - _e2097) - (_e2099 * _e2103));
                                let _e2110 = function_(_e2067, (_e2068 + 59f));
                                let _e2112 = (((_e2066 - _e2068) - _e2097) - (_e2099 * _e2110));
                                let _e2117 = (((_e411.y * (_e2105 * 0.011235955f)) + (_e411.z * (_e2112 * 0.011235955f))) / _e411.x);
                                let _e2123 = ((0.00012624668f * ((_e2105 * _e2105) + (_e2112 * _e2112))) + (_e2117 * _e2117));
                                let _e2124 = (_e2096 * _e2096);
                                let _e2125 = (_e2123 >= _e2124);
                                if _e2125 {
                                    phi_19524_ = vec3<f32>();
                                } else {
                                    let _e2126 = (_e2094 * _e2094);
                                    let _e2129 = (_e2126 + ((0.27f * _e651) * _e651));
                                    let _e2132 = (2.5f * (1f - (_e2123 / _e2124)));
                                    if (_e2132 != _e2132) {
                                        phi_19632_ = true;
                                    } else {
                                        phi_19632_ = (0f >= _e2132);
                                    }
                                    let _e2136 = phi_19632_;
                                    let _e2137 = select(_e2132, 0f, _e2136);
                                    if (_e2137 != _e2137) {
                                        phi_19647_ = true;
                                    } else {
                                        phi_19647_ = (1f <= _e2137);
                                    }
                                    let _e2141 = phi_19647_;
                                    let _e2142 = select(_e2137, 1f, _e2141);
                                    let _e2157 = function_((_e2067 - 53f), (_e2068 + 29f));
                                    let _e2158 = (_e2157 - 0.63f);
                                    let _e2169 = ((((((((0.052f + (0.48f * _e2092)) * _e2126) / _e2129) * exp2(((-0.72135f * _e2123) / _e2129))) * ((_e2142 * _e2142) * (3f - (2f * _e2142)))) * _e2085) * _e2059) * _e2043);
                                    phi_19524_ = vec3<f32>(((1f + (0.48f * _e2158)) * _e2169), ((1f - ((0.32f * _e2158) * _e2158)) * _e2169), ((1f - (0.85f * _e2158)) * _e2169));
                                }
                                let _e2175 = phi_19524_;
                                phi_19526_ = _e2175;
                                phi_19527_ = _e2125;
                            }
                            let _e2177 = phi_19526_;
                            let _e2179 = phi_19527_;
                            phi_19532_ = _e2177;
                            phi_19533_ = _e2179;
                        }
                        let _e2181 = phi_19532_;
                        let _e2183 = phi_19533_;
                        let _e2185 = select(_e2181, vec3<f32>(0f, 0f, 0f), vec3(_e2183));
                        let _e2192 = abs(_e411.y);
                        let _e2194 = ((_e2192 - 0.23f) * 5f);
                        if (_e2194 != _e2194) {
                            phi_19795_ = true;
                        } else {
                            phi_19795_ = (0f >= _e2194);
                        }
                        let _e2198 = phi_19795_;
                        let _e2199 = select(_e2194, 0f, _e2198);
                        if (_e2199 != _e2199) {
                            phi_19810_ = true;
                        } else {
                            phi_19810_ = (1f <= _e2199);
                        }
                        let _e2203 = phi_19810_;
                        let _e2204 = select(_e2199, 1f, _e2203);
                        let _e2208 = ((_e2204 * _e2204) * (3f - (2f * _e2204)));
                        if (_e2208 <= 0f) {
                            phi_19775_ = vec3<f32>();
                            phi_19776_ = true;
                        } else {
                            let _e2213 = ((_e411.z * 103f) + select(-141f, 141f, (_e411.y > 0f)));
                            let _e2215 = ((_e411.x * 103f) + 1957f);
                            let _e2216 = floor(_e2213);
                            let _e2217 = floor(_e2215);
                            let _e2218 = function_(_e2216, _e2217);
                            let _e2220 = ((_e1764 - _e2218) * 16f);
                            if (_e2220 != _e2220) {
                                phi_19835_ = true;
                            } else {
                                phi_19835_ = (0f >= _e2220);
                            }
                            let _e2224 = phi_19835_;
                            let _e2225 = select(_e2220, 0f, _e2224);
                            if (_e2225 != _e2225) {
                                phi_19850_ = true;
                            } else {
                                phi_19850_ = (1f <= _e2225);
                            }
                            let _e2229 = phi_19850_;
                            let _e2230 = select(_e2225, 1f, _e2229);
                            let _e2234 = ((_e2230 * _e2230) * (3f - (2f * _e2230)));
                            if (_e2234 <= 0f) {
                                phi_19769_ = vec3<f32>();
                                phi_19770_ = true;
                            } else {
                                let _e2238 = function_((_e2216 + 31f), (_e2217 - 97f));
                                let _e2239 = (_e2238 * _e2238);
                                let _e2241 = ((_e2239 * _e2239) * _e2239);
                                let _e2243 = (0.00039f + (0.00054f * _e2241));
                                let _e2245 = (0.0015f + (0.00145f * _e2241));
                                let _e2246 = (_e2245 * 103f);
                                let _e2248 = (1f - (_e2245 * 206f));
                                let _e2252 = function_((_e2216 + 73f), _e2217);
                                let _e2254 = (((_e2213 - _e2216) - _e2246) - (_e2248 * _e2252));
                                let _e2259 = function_(_e2216, (_e2217 + 59f));
                                let _e2261 = (((_e2215 - _e2217) - _e2246) - (_e2248 * _e2259));
                                let _e2266 = (((_e411.z * (_e2254 * 0.009708738f)) + (_e411.x * (_e2261 * 0.009708738f))) / _e411.y);
                                let _e2272 = ((0.000094259594f * ((_e2254 * _e2254) + (_e2261 * _e2261))) + (_e2266 * _e2266));
                                let _e2273 = (_e2245 * _e2245);
                                let _e2274 = (_e2272 >= _e2273);
                                if _e2274 {
                                    phi_19767_ = vec3<f32>();
                                } else {
                                    let _e2275 = (_e2243 * _e2243);
                                    let _e2278 = (_e2275 + ((0.27f * _e651) * _e651));
                                    let _e2281 = (2.5f * (1f - (_e2272 / _e2273)));
                                    if (_e2281 != _e2281) {
                                        phi_19875_ = true;
                                    } else {
                                        phi_19875_ = (0f >= _e2281);
                                    }
                                    let _e2285 = phi_19875_;
                                    let _e2286 = select(_e2281, 0f, _e2285);
                                    if (_e2286 != _e2286) {
                                        phi_19890_ = true;
                                    } else {
                                        phi_19890_ = (1f <= _e2286);
                                    }
                                    let _e2290 = phi_19890_;
                                    let _e2291 = select(_e2286, 1f, _e2290);
                                    let _e2306 = function_((_e2216 - 53f), (_e2217 + 29f));
                                    let _e2307 = (_e2306 - 0.63f);
                                    let _e2318 = ((((((((0.052f + (0.48f * _e2241)) * _e2275) / _e2278) * exp2(((-0.72135f * _e2272) / _e2278))) * ((_e2291 * _e2291) * (3f - (2f * _e2291)))) * _e2234) * _e2208) * _e2192);
                                    phi_19767_ = vec3<f32>(((1f + (0.48f * _e2307)) * _e2318), ((1f - ((0.32f * _e2307) * _e2307)) * _e2318), ((1f - (0.85f * _e2307)) * _e2318));
                                }
                                let _e2324 = phi_19767_;
                                phi_19769_ = _e2324;
                                phi_19770_ = _e2274;
                            }
                            let _e2326 = phi_19769_;
                            let _e2328 = phi_19770_;
                            phi_19775_ = _e2326;
                            phi_19776_ = _e2328;
                        }
                        let _e2330 = phi_19775_;
                        let _e2332 = phi_19776_;
                        let _e2334 = select(_e2330, vec3<f32>(0f, 0f, 0f), vec3(_e2332));
                        let _e2341 = abs(_e411.z);
                        let _e2343 = ((_e2341 - 0.23f) * 5f);
                        if (_e2343 != _e2343) {
                            phi_20038_ = true;
                        } else {
                            phi_20038_ = (0f >= _e2343);
                        }
                        let _e2347 = phi_20038_;
                        let _e2348 = select(_e2343, 0f, _e2347);
                        if (_e2348 != _e2348) {
                            phi_20053_ = true;
                        } else {
                            phi_20053_ = (1f <= _e2348);
                        }
                        let _e2352 = phi_20053_;
                        let _e2353 = select(_e2348, 1f, _e2352);
                        let _e2357 = ((_e2353 * _e2353) * (3f - (2f * _e2353)));
                        if (_e2357 <= 0f) {
                            phi_20018_ = vec3<f32>();
                            phi_20019_ = true;
                        } else {
                            let _e2362 = ((_e411.x * 76f) + select(-141f, 141f, (_e411.z > 0f)));
                            let _e2364 = ((_e411.y * 76f) + 1444f);
                            let _e2365 = floor(_e2362);
                            let _e2366 = floor(_e2364);
                            let _e2367 = function_(_e2365, _e2366);
                            let _e2369 = ((_e1764 - _e2367) * 16f);
                            if (_e2369 != _e2369) {
                                phi_20078_ = true;
                            } else {
                                phi_20078_ = (0f >= _e2369);
                            }
                            let _e2373 = phi_20078_;
                            let _e2374 = select(_e2369, 0f, _e2373);
                            if (_e2374 != _e2374) {
                                phi_20093_ = true;
                            } else {
                                phi_20093_ = (1f <= _e2374);
                            }
                            let _e2378 = phi_20093_;
                            let _e2379 = select(_e2374, 1f, _e2378);
                            let _e2383 = ((_e2379 * _e2379) * (3f - (2f * _e2379)));
                            if (_e2383 <= 0f) {
                                phi_20012_ = vec3<f32>();
                                phi_20013_ = true;
                            } else {
                                let _e2387 = function_((_e2365 + 31f), (_e2366 - 97f));
                                let _e2388 = (_e2387 * _e2387);
                                let _e2390 = ((_e2388 * _e2388) * _e2388);
                                let _e2392 = (0.00039f + (0.00054f * _e2390));
                                let _e2394 = (0.0015f + (0.00145f * _e2390));
                                let _e2395 = (_e2394 * 76f);
                                let _e2397 = (1f - (_e2394 * 152f));
                                let _e2401 = function_((_e2365 + 73f), _e2366);
                                let _e2403 = (((_e2362 - _e2365) - _e2395) - (_e2397 * _e2401));
                                let _e2408 = function_(_e2365, (_e2366 + 59f));
                                let _e2410 = (((_e2364 - _e2366) - _e2395) - (_e2397 * _e2408));
                                let _e2415 = (((_e411.x * (_e2403 * 0.013157895f)) + (_e411.y * (_e2410 * 0.013157895f))) / _e411.z);
                                let _e2421 = ((0.0001731302f * ((_e2403 * _e2403) + (_e2410 * _e2410))) + (_e2415 * _e2415));
                                let _e2422 = (_e2394 * _e2394);
                                let _e2423 = (_e2421 >= _e2422);
                                if _e2423 {
                                    phi_20010_ = vec3<f32>();
                                } else {
                                    let _e2424 = (_e2392 * _e2392);
                                    let _e2427 = (_e2424 + ((0.27f * _e651) * _e651));
                                    let _e2430 = (2.5f * (1f - (_e2421 / _e2422)));
                                    if (_e2430 != _e2430) {
                                        phi_20118_ = true;
                                    } else {
                                        phi_20118_ = (0f >= _e2430);
                                    }
                                    let _e2434 = phi_20118_;
                                    let _e2435 = select(_e2430, 0f, _e2434);
                                    if (_e2435 != _e2435) {
                                        phi_20133_ = true;
                                    } else {
                                        phi_20133_ = (1f <= _e2435);
                                    }
                                    let _e2439 = phi_20133_;
                                    let _e2440 = select(_e2435, 1f, _e2439);
                                    let _e2455 = function_((_e2365 - 53f), (_e2366 + 29f));
                                    let _e2456 = (_e2455 - 0.63f);
                                    let _e2467 = ((((((((0.052f + (0.48f * _e2390)) * _e2424) / _e2427) * exp2(((-0.72135f * _e2421) / _e2427))) * ((_e2440 * _e2440) * (3f - (2f * _e2440)))) * _e2383) * _e2357) * _e2341);
                                    phi_20010_ = vec3<f32>(((1f + (0.48f * _e2456)) * _e2467), ((1f - ((0.32f * _e2456) * _e2456)) * _e2467), ((1f - (0.85f * _e2456)) * _e2467));
                                }
                                let _e2473 = phi_20010_;
                                phi_20012_ = _e2473;
                                phi_20013_ = _e2423;
                            }
                            let _e2475 = phi_20012_;
                            let _e2477 = phi_20013_;
                            phi_20018_ = _e2475;
                            phi_20019_ = _e2477;
                        }
                        let _e2479 = phi_20018_;
                        let _e2481 = phi_20019_;
                        phi_7474_ = (_e637 + (vec3<f32>((((0.0031f + _e2036.x) + _e2185.x) + _e2334.x), (((0.0047f + _e2036.y) + _e2185.y) + _e2334.y), (((0.0078f + _e2036.z) + _e2185.z) + _e2334.z)) + select(_e2479, vec3<f32>(0f, 0f, 0f), vec3(_e2481))));
                    } else {
                        phi_7474_ = _e637;
                    }
                    let _e2488 = phi_7474_;
                    phi_7490_ = vec3<f32>((_e1692.x + (_e2488.x * _e1745)), (_e1692.y + (_e2488.y * _e1745)), (_e1692.z + (_e2488.z * _e1745)));
                } else {
                    phi_7490_ = _e1692;
                }
                let _e2503 = phi_7490_;
                phi_7491_ = _e2503;
            } else {
                phi_7491_ = _e1692;
            }
            let _e2505 = phi_7491_;
            let _e2508 = select(0f, _e2505.x, (_e2505.x > 0f));
            let _e2511 = select(0f, _e2505.y, (_e2505.y > 0f));
            let _e2514 = select(0f, _e2505.z, (_e2505.z > 0f));
            let _e2516 = select(65504f, _e2508, (_e2508 < 65504f));
            let _e2518 = select(65504f, _e2511, (_e2511 < 65504f));
            let _e2520 = select(65504f, _e2514, (_e2514 < 65504f));
            let _e2525 = global_1.member.member_4[0u];
            let _e2526 = (_e2525 <= 0.5f);
            if _e2526 {
                let _e2530 = global_1.member.member_4[1u];
                if (_e2530 >= 0.5f) {
                    let _e2539 = (select(0i, select(select(i32(_e426), i32(-2147483648), (_e426 < -2147483600f)), 2147483647i, (_e426 > 2147483500f)), (_e426 == _e426)) - 1i);
                    let _e2547 = (select(0i, select(select(i32(_e431), i32(-2147483648), (_e431 < -2147483600f)), 2147483647i, (_e431 > 2147483500f)), (_e431 == _e431)) - 1i);
                    let _e2548 = (_e400 - 1i);
                    let _e2549 = (_e408 - 1i);
                    let _e2554 = (_e400 + 1i);
                    let _e2555 = (_e408 + 1i);
                    let _e2560 = vec2<i32>(select(0i, _e2548, (_e2548 > 0i)), _e408);
                    let _e2561 = textureLoad(global_2, _e2560, 0u);
                    let _e2562 = textureLoad(global_3, _e2560, 0u);
                    let _e2564 = (_e2562.w == 0f);
                    let _e2566 = (_e410.x > 0f);
                    let _e2587 = vec2<i32>(select(_e2539, _e2554, (_e2554 < _e2539)), _e408);
                    let _e2588 = textureLoad(global_2, _e2587, 0u);
                    let _e2589 = textureLoad(global_3, _e2587, 0u);
                    let _e2591 = (_e2589.w == 0f);
                    let _e2610 = vec2<i32>(_e400, select(0i, _e2549, (_e2549 > 0i)));
                    let _e2611 = textureLoad(global_2, _e2610, 0u);
                    let _e2612 = textureLoad(global_3, _e2610, 0u);
                    let _e2614 = (_e2612.w == 0f);
                    let _e2633 = vec2<i32>(_e400, select(_e2547, _e2555, (_e2555 < _e2547)));
                    let _e2634 = textureLoad(global_2, _e2633, 0u);
                    let _e2635 = textureLoad(global_3, _e2633, 0u);
                    let _e2637 = (_e2635.w == 0f);
                    let _e2655 = ((((((_e2566 != (_e2561.x > 0f)) || (_e437 != _e2564)) || ((_e437 && _e2564) && ((((_e411.x * _e2562.x) + (_e411.y * _e2562.y)) + (_e411.z * _e2562.z)) < 0.96f))) || (((_e2566 != (_e2588.x > 0f)) || (_e437 != _e2591)) || ((_e437 && _e2591) && ((((_e411.x * _e2589.x) + (_e411.y * _e2589.y)) + (_e411.z * _e2589.z)) < 0.96f)))) || (((_e2566 != (_e2611.x > 0f)) || (_e437 != _e2614)) || ((_e437 && _e2614) && ((((_e411.x * _e2612.x) + (_e411.y * _e2612.y)) + (_e411.z * _e2612.z)) < 0.96f)))) || (((_e2566 != (_e2634.x > 0f)) || (_e437 != _e2637)) || ((_e437 && _e2637) && ((((_e411.x * _e2635.x) + (_e411.y * _e2635.y)) + (_e411.z * _e2635.z)) < 0.96f))));
                    if _e2655 {
                        phi_26069_ = false;
                        phi_7741_ = vec3<f32>(0f, 0f, 0f);
                        phi_7744_ = vec2<f32>(0.4f, 0.2f);
                        phi_7746_ = 0u;
                        loop {
                            let _e2657 = phi_26069_;
                            let _e2659 = phi_7741_;
                            let _e2661 = phi_7744_;
                            let _e2663 = phi_7746_;
                            local_61 = _e2659;
                            local_62 = _e2659;
                            local_63 = _e2659;
                            let _e2664 = (_e2663 < 4u);
                            if _e2664 {
                                let _e2675 = (((2f * ((_e392.x + _e2661.x) + _e415)) - _e426) / _e431);
                                let _e2676 = ((_e431 - (2f * ((_e392.y + _e2661.y) + _e420))) / _e431);
                                let _e2680 = global_1.member.member_1[0u];
                                let _e2684 = global_1.member.member_1[1u];
                                let _e2688 = global_1.member.member_1[2u];
                                let _e2689 = sin(_e2688);
                                let _e2690 = cos(_e2688);
                                let _e2693 = select(_e2690, 0f, (abs(_e2690) < 0.0000001f));
                                let _e2694 = (_e2680 * _e2680);
                                let _e2695 = (1f - _e2694);
                                if (_e2695 != _e2695) {
                                    phi_20170_ = true;
                                } else {
                                    phi_20170_ = (0f >= _e2695);
                                }
                                let _e2699 = phi_20170_;
                                let _e2701 = sqrt(select(_e2695, 0f, _e2699));
                                let _e2702 = (1f + _e2701);
                                let _e2703 = (1f - _e2701);
                                let _e2706 = ((_e2684 - _e2702) * (_e2684 - _e2703));
                                let _e2707 = (_e2684 * _e2684);
                                let _e2710 = (_e2707 + ((_e2694 * _e2693) * _e2693));
                                let _e2711 = (_e2707 + _e2694);
                                let _e2716 = ((_e2711 * _e2711) - (((_e2694 * _e2706) * _e2689) * _e2689));
                                let _e2720 = global_1.member.member_5[0u];
                                let _e2725 = global_1.member.member_5[1u];
                                let _e2728 = (((_e2675 * _e2720) - (_e2676 * _e2725)) * _e641);
                                let _e2732 = (((_e2675 * _e2725) + (_e2676 * _e2720)) * _e641);
                                let _e2738 = (1f / sqrt(((1f + (_e2728 * _e2728)) + (_e2732 * _e2732))));
                                let _e2742 = global_1.member.member_2[1u];
                                let _e2743 = cos(_e2742);
                                let _e2744 = sin(_e2742);
                                let _e2748 = global_1.member.member_2[0u];
                                let _e2749 = cos(_e2748);
                                let _e2750 = sin(_e2748);
                                let _e2752 = (_e2743 - (_e2732 * _e2744));
                                let _e2756 = (((_e2728 * _e2750) - (_e2752 * _e2749)) * _e2738);
                                let _e2764 = (((_e2728 * _e2749) + (_e2752 * _e2750)) * _e2738);
                                let _e2768 = global_1.member.member_2[2u];
                                let _e2772 = global_1.member.member_2[3u];
                                let _e2778 = (1f / sqrt(((1f - (_e2768 * _e2768)) - (_e2772 * _e2772))));
                                let _e2781 = ((_e2772 * _e2756) + (_e2768 * _e2764));
                                let _e2786 = (_e2778 * (1f - ((_e2778 * _e2781) / (_e2778 + 1f))));
                                let _e2791 = (-((-((_e2744 + (_e2732 * _e2743))) * _e2738)) * sqrt(_e2710));
                                let _e2796 = (((_e2786 * _e2768) - _e2764) * sqrt((_e2716 / _e2710)));
                                let _e2797 = (_e2689 * _e2796);
                                let _e2798 = (_e2706 * _e2710);
                                let _e2804 = (2f * _e2680);
                                let _e2808 = (((sqrt((_e2798 / _e2716)) * _e2778) * (1f - _e2781)) + (((_e2804 * _e2684) * _e2797) / _e2716));
                                let _e2809 = (_e2680 * _e2808);
                                let _e2810 = (_e2791 * _e2791);
                                let _e2813 = (_e2809 * _e2809);
                                let _e2816 = (_e2810 + ((_e2693 * _e2693) * ((_e2796 * _e2796) - _e2813)));
                                let _e2818 = (_e2796 - (_e2809 * _e2689));
                                let _e2820 = (_e2816 + (_e2797 * _e2797));
                                let _e2823 = (3f * (_e2810 + (_e2818 * _e2818)));
                                let _e2825 = ((2f * _e2694) * _e2816);
                                if (_e2530 < 0.5f) {
                                    phi_7972_ = 96u;
                                    phi_7973_ = 0.48f;
                                    phi_7974_ = 0.3f;
                                } else {
                                    let _e2837 = (_e2530 < 1.5f);
                                    phi_7972_ = select(320u, 160u, _e2837);
                                    phi_7973_ = select(0.17f, 0.32f, _e2837);
                                    phi_7974_ = select(0.1f, 0.19f, _e2837);
                                }
                                let _e2842 = phi_7972_;
                                let _e2844 = phi_7973_;
                                let _e2846 = phi_7974_;
                                let _e2847 = (2f * _e2813);
                                let _e2852 = (_e2846 / sqrt(((_e2820 + _e2847) + (_e2808 * _e2808))));
                                let _e2853 = (1f / _e2702);
                                let _e2857 = global_1.member.member_3[0u];
                                let _e2858 = (1f / _e2857);
                                let _e2862 = global_1.member.member_3[1u];
                                let _e2863 = (1f / _e2862);
                                let _e2864 = (_e2813 - _e2820);
                                let _e2869 = (_e2853 * (_e2864 + (_e2853 * (_e2823 - (_e2825 * _e2853)))));
                                let _e2870 = (_e655 > 0.5f);
                                if _e2870 {
                                    phi_8007_ = (_e655 < 2.5f);
                                } else {
                                    phi_8007_ = false;
                                }
                                let _e2873 = phi_8007_;
                                if _e656 {
                                    let _e2877 = global_1.member.member_5[2u];
                                    phi_8019_ = (_e2877 > 0f);
                                } else {
                                    phi_8019_ = false;
                                }
                                let _e2880 = phi_8019_;
                                phi_8021_ = vec2<f32>(0f, 0f);
                                phi_8024_ = vec4<f32>(((((_e2786 * _e2772) - _e2756) * sqrt(_e2798)) / _e2707), (-(_e2693) * _e2791), -(_e2796), (_e2689 * _e2791));
                                phi_8026_ = 0u;
                                phi_8028_ = vec4<f32>(0f, 0f, 0f, 0f);
                                phi_8030_ = vec4<f32>((1f / _e2684), _e2689, 0f, _e2693);
                                loop {
                                    let _e2882 = phi_8021_;
                                    let _e2884 = phi_8024_;
                                    let _e2886 = phi_8026_;
                                    let _e2888 = phi_8028_;
                                    let _e2890 = phi_8030_;
                                    local_54 = _e2890;
                                    local_55 = _e2890;
                                    local_56 = _e2890;
                                    local_57 = _e2890;
                                    local_58 = _e2888;
                                    local_59 = _e2888;
                                    local_60 = _e2888;
                                    let _e2891 = (_e2886 < _e2842);
                                    if _e2891 {
                                        let _e2892 = -(_e2820);
                                        let _e2896 = (_e2892 - ((_e2847 * _e2890.w) * _e2890.w));
                                        let _e2902 = (_e2890.x * (_e2864 + (_e2890.x * (_e2823 - (_e2825 * _e2890.x)))));
                                        let _e2904 = (_e2896 * _e2890.y);
                                        let _e2906 = (_e2896 * _e2890.z);
                                        let _e2908 = ((_e2896 + _e2813) * _e2890.w);
                                        if (_e2890.x >= _e2858) {
                                            if (_e2884.x >= 0f) {
                                                if (_e2902 >= 0f) {
                                                    phi_8078_ = (_e2869 < 0f);
                                                } else {
                                                    phi_8078_ = true;
                                                }
                                                let _e2916 = phi_8078_;
                                                phi_8079_ = _e2916;
                                            } else {
                                                phi_8079_ = true;
                                            }
                                            let _e2918 = phi_8079_;
                                            phi_8080_ = _e2918;
                                        } else {
                                            phi_8080_ = true;
                                        }
                                        let _e2920 = phi_8080_;
                                        if _e2920 {
                                            if _e2873 {
                                                if (_e2888.x == 0f) {
                                                    phi_8096_ = true;
                                                } else {
                                                    phi_8096_ = (_e655 > 1.5f);
                                                }
                                                let _e2925 = phi_8096_;
                                                phi_8097_ = _e2925;
                                            } else {
                                                phi_8097_ = false;
                                            }
                                            let _e2927 = phi_8097_;
                                            let _e2928 = (_e2853 - _e2890.x);
                                            if (_e2928 != _e2928) {
                                                phi_20185_ = true;
                                            } else {
                                                phi_20185_ = (0.000005f >= _e2928);
                                            }
                                            let _e2932 = phi_20185_;
                                            let _e2933 = select(_e2928, 0.000005f, _e2932);
                                            if select(_e2880, true, _e2927) {
                                                if (_e2890.x >= _e2863) {
                                                    phi_8121_ = true;
                                                } else {
                                                    phi_8121_ = (_e2884.x > 0f);
                                                }
                                                let _e2939 = phi_8121_;
                                                if _e2939 {
                                                    if (_e2933 != _e2933) {
                                                        phi_20200_ = true;
                                                    } else {
                                                        phi_20200_ = (_e2890.x <= _e2933);
                                                    }
                                                    let _e2943 = phi_20200_;
                                                    phi_8127_ = select(_e2933, _e2890.x, _e2943);
                                                } else {
                                                    phi_8127_ = _e2933;
                                                }
                                                let _e2946 = phi_8127_;
                                                phi_8128_ = _e2946;
                                            } else {
                                                phi_8128_ = _e2933;
                                            }
                                            let _e2948 = phi_8128_;
                                            let _e2954 = (abs(_e2884.x) + ((0.5f * _e2852) * abs(_e2902)));
                                            if (_e2954 != _e2954) {
                                                phi_20215_ = true;
                                            } else {
                                                phi_20215_ = (0.000000000001f >= _e2954);
                                            }
                                            let _e2959 = phi_20215_;
                                            let _e2961 = ((_e2844 * _e2948) / select(_e2954, 0.000000000001f, _e2959));
                                            if (_e2852 != _e2852) {
                                                phi_20230_ = true;
                                            } else {
                                                phi_20230_ = (_e2961 <= _e2852);
                                            }
                                            let _e2965 = phi_20230_;
                                            let _e2966 = select(_e2852, _e2961, _e2965);
                                            let _e2967 = (_e2966 * _e2966);
                                            let _e2968 = (_e2884.x * _e2966);
                                            let _e2970 = (_e2884.y * _e2966);
                                            let _e2972 = (_e2884.z * _e2966);
                                            let _e2974 = (_e2884.w * _e2966);
                                            let _e2983 = (0.125f * _e2967);
                                            let _e2988 = ((_e2890.x + (_e2968 * 0.5f)) + (_e2902 * _e2983));
                                            let _e2991 = ((_e2890.w + (_e2974 * 0.5f)) + (_e2908 * _e2983));
                                            let _e2994 = (_e2892 - ((_e2847 * _e2991) * _e2991));
                                            let _e2999 = (_e2988 * (_e2864 + (_e2988 * (_e2823 - (_e2825 * _e2988)))));
                                            let _e3000 = (_e2994 * ((_e2890.y + (_e2970 * 0.5f)) + (_e2904 * _e2983)));
                                            let _e3001 = (_e2994 * ((_e2890.z + (_e2972 * 0.5f)) + (_e2906 * _e2983)));
                                            let _e3003 = ((_e2994 + _e2813) * _e2991);
                                            let _e3008 = (0.5f * _e2967);
                                            let _e3013 = ((_e2890.x + _e2968) + (_e2999 * _e3008));
                                            let _e3016 = ((_e2890.w + _e2974) + (_e3003 * _e3008));
                                            let _e3019 = (_e2892 - ((_e2847 * _e3016) * _e3016));
                                            let _e3037 = (_e2967 * 0.16666667f);
                                            let _e3038 = ((_e2902 + (_e2999 * 2f)) * _e3037);
                                            let _e3039 = ((_e2904 + (_e3000 * 2f)) * _e3037);
                                            let _e3040 = ((_e2906 + (_e3001 * 2f)) * _e3037);
                                            let _e3041 = ((_e2908 + (_e3003 * 2f)) * _e3037);
                                            let _e3054 = (_e2966 * 0.16666667f);
                                            let _e3055 = (((_e2902 + (_e2999 * 4f)) + (_e3013 * (_e2864 + (_e3013 * (_e2823 - (_e2825 * _e3013)))))) * _e3054);
                                            let _e3056 = (((_e2904 + (_e3000 * 4f)) + (_e3019 * ((_e2890.y + _e2970) + (_e3000 * _e3008)))) * _e3054);
                                            let _e3057 = (((_e2906 + (_e3001 * 4f)) + (_e3019 * ((_e2890.z + _e2972) + (_e3001 * _e3008)))) * _e3054);
                                            let _e3058 = (((_e2908 + (_e3003 * 4f)) + ((_e3019 + _e2813) * _e3016)) * _e3054);
                                            let _e3059 = (_e2968 + _e3038);
                                            let _e3062 = (_e2974 + _e3041);
                                            let _e3063 = (_e2890.x + _e3059);
                                            let _e3064 = (_e2890.w + _e3062);
                                            let _e3066 = (_e2890 + vec4<f32>(_e3059, (_e2970 + _e3039), (_e2972 + _e3040), _e3062));
                                            let _e3071 = (_e3055 * _e2966);
                                            let _e3072 = (_e3056 * _e2966);
                                            let _e3073 = (_e3057 * _e2966);
                                            let _e3074 = (_e3058 * _e2966);
                                            let _e3075 = ((_e3038 * 3f) - _e3071);
                                            let _e3076 = ((_e3039 * 3f) - _e3072);
                                            let _e3077 = ((_e3040 * 3f) - _e3073);
                                            let _e3078 = ((_e3041 * 3f) - _e3074);
                                            let _e3083 = (_e3071 - (_e3038 * 2f));
                                            let _e3084 = (_e3072 - (_e3039 * 2f));
                                            let _e3085 = (_e3073 - (_e3040 * 2f));
                                            let _e3086 = (_e3074 - (_e3041 * 2f));
                                            if _e2927 {
                                                if (_e2890.w > 0f) {
                                                    phi_8293_ = (_e3064 > 0f);
                                                } else {
                                                    phi_8293_ = true;
                                                }
                                                let _e3091 = phi_8293_;
                                                if _e3091 {
                                                    if (_e2890.w < 0f) {
                                                        phi_8306_ = (_e3064 >= 0f);
                                                    } else {
                                                        phi_8306_ = false;
                                                    }
                                                    let _e3095 = phi_8306_;
                                                    phi_8307_ = _e3095;
                                                } else {
                                                    phi_8307_ = true;
                                                }
                                                let _e3097 = phi_8307_;
                                                if _e3097 {
                                                    let _e3099 = (_e2890.w / (_e2890.w - _e3064));
                                                    let _e3113 = (_e3099 - ((_e2890.w + (_e3099 * (_e2974 + (_e3099 * (_e3078 + (_e3099 * _e3086)))))) / (_e2974 + (_e3099 * ((2f * _e3078) + ((3f * _e3099) * _e3086))))));
                                                    let _e3115 = select(_e3113, 0f, (_e3113 < 0f));
                                                    let _e3117 = select(_e3115, 1f, (_e3115 > 1f));
                                                    let _e3133 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3117)) * _e3117)) * _e3117));
                                                    if (_e3133 >= _e2863) {
                                                        if (_e3133 <= _e2858) {
                                                            let _e3140 = (0.11270166f * _e3117);
                                                            let _e3151 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3140)) * _e3140)) * _e3140));
                                                            let _e3158 = (2f * _e2808);
                                                            let _e3159 = (_e2680 * _e2797);
                                                            let _e3163 = ((_e3151 * (_e3158 - (_e3159 * _e3151))) / ((1f - (_e2702 * _e3151)) * (1f - (_e2703 * _e3151))));
                                                            let _e3164 = (_e2680 * (_e2890.w + ((_e2974 + ((_e3078 + (_e3086 * _e3140)) * _e3140)) * _e3140)));
                                                            let _e3174 = (0.5f * _e3117);
                                                            let _e3185 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3174)) * _e3174)) * _e3174));
                                                            let _e3195 = ((_e3185 * (_e3158 - (_e3159 * _e3185))) / ((1f - (_e2702 * _e3185)) * (1f - (_e2703 * _e3185))));
                                                            let _e3196 = (_e2680 * (_e2890.w + ((_e2974 + ((_e3078 + (_e3086 * _e3174)) * _e3174)) * _e3174)));
                                                            let _e3207 = (0.88729835f * _e3117);
                                                            let _e3218 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3207)) * _e3207)) * _e3207));
                                                            let _e3228 = ((_e3218 * (_e3158 - (_e3159 * _e3218))) / ((1f - (_e2702 * _e3218)) * (1f - (_e2703 * _e3218))));
                                                            let _e3229 = (_e2680 * (_e2890.w + ((_e2974 + ((_e3078 + (_e3086 * _e3207)) * _e3207)) * _e3207)));
                                                            let _e3249 = ((_e2966 * _e3117) * 0.055555556f);
                                                            let _e3257 = global_1.member.member_1[3u];
                                                            let _e3262 = (_e3133 * sqrt(_e3133));
                                                            let _e3266 = ((1f - (3f * _e3133)) + (_e2804 * _e3262));
                                                            if (_e3266 != _e3266) {
                                                                phi_20245_ = true;
                                                            } else {
                                                                phi_20245_ = (0f >= _e3266);
                                                            }
                                                            let _e3270 = phi_20245_;
                                                            let _e3278 = vec4<f32>((1f / _e3133), ((_e3257 + atan2((_e2890.z + ((_e2972 + ((_e3077 + (_e3085 * _e3117)) * _e3117)) * _e3117)), (_e2890.y + ((_e2970 + ((_e3076 + (_e3084 * _e3117)) * _e3117)) * _e3117)))) - (_e2882.x + ((((_e2680 * (_e3163 + _e3228)) * 5f) + ((_e2680 * _e3195) * 8f)) * _e3249))), (sqrt(select(_e3266, 0f, _e3270)) / (_e2808 + ((_e2809 - _e2797) * _e3262))), (_e2882.y + ((((((_e2808 * ((1f / (_e3151 * _e3151)) + (_e3164 * _e3164))) + ((2f / _e3151) * (_e2808 + _e3163))) + ((_e2808 * ((1f / (_e3218 * _e3218)) + (_e3229 * _e3229))) + ((2f / _e3218) * (_e2808 + _e3228)))) * 5f) + (((_e2808 * ((1f / (_e3185 * _e3185)) + (_e3196 * _e3196))) + ((2f / _e3185) * (_e2808 + _e3195))) * 8f)) * _e3249)));
                                                            phi_8526_ = _e3278;
                                                            phi_8527_ = _e3278;
                                                            phi_8528_ = (_e2888.x <= 0f);
                                                        } else {
                                                            phi_8526_ = vec4<f32>();
                                                            phi_8527_ = _e2888;
                                                            phi_8528_ = true;
                                                        }
                                                        let _e3283 = phi_8526_;
                                                        let _e3285 = phi_8527_;
                                                        let _e3287 = phi_8528_;
                                                        phi_8529_ = _e3283;
                                                        phi_8530_ = _e3285;
                                                        phi_8531_ = _e3287;
                                                    } else {
                                                        phi_8529_ = vec4<f32>();
                                                        phi_8530_ = _e2888;
                                                        phi_8531_ = true;
                                                    }
                                                    let _e3289 = phi_8529_;
                                                    let _e3291 = phi_8530_;
                                                    let _e3293 = phi_8531_;
                                                    phi_8535_ = _e3291;
                                                    phi_8536_ = _e3289;
                                                    phi_8537_ = _e3293;
                                                } else {
                                                    phi_8535_ = _e2888;
                                                    phi_8536_ = vec4<f32>();
                                                    phi_8537_ = true;
                                                }
                                                let _e3295 = phi_8535_;
                                                let _e3297 = phi_8536_;
                                                let _e3299 = phi_8537_;
                                                phi_8538_ = _e3295;
                                                phi_8539_ = _e3297;
                                                phi_8540_ = _e3299;
                                            } else {
                                                phi_8538_ = _e2888;
                                                phi_8539_ = vec4<f32>();
                                                phi_8540_ = true;
                                            }
                                            let _e3301 = phi_8538_;
                                            let _e3303 = phi_8539_;
                                            let _e3305 = phi_8540_;
                                            if _e3305 {
                                                let _e3306 = (_e3063 >= _e2853);
                                                if _e3306 {
                                                    phi_8549_ = true;
                                                } else {
                                                    phi_8549_ = (_e3063 <= 0f);
                                                }
                                                let _e3309 = phi_8549_;
                                                if _e2880 {
                                                    if (_e3301.w < 1f) {
                                                        let _e3312 = (_e2890.x != _e2890.x);
                                                        if _e3312 {
                                                            phi_20260_ = true;
                                                        } else {
                                                            phi_20260_ = (_e3063 >= _e2890.x);
                                                        }
                                                        let _e3315 = phi_20260_;
                                                        let _e3317 = (select(_e2890.x, _e3063, _e3315) > _e2863);
                                                        if _e3317 {
                                                            if _e3312 {
                                                                phi_20275_ = true;
                                                            } else {
                                                                phi_20275_ = (_e3063 <= _e2890.x);
                                                            }
                                                            let _e3320 = phi_20275_;
                                                            phi_8567_ = (select(_e2890.x, _e3063, _e3320) < _e2858);
                                                        } else {
                                                            phi_8567_ = bool();
                                                        }
                                                        let _e3324 = phi_8567_;
                                                        phi_8569_ = _e3324;
                                                        phi_8570_ = !(_e3317);
                                                    } else {
                                                        phi_8569_ = bool();
                                                        phi_8570_ = true;
                                                    }
                                                    let _e3327 = phi_8569_;
                                                    let _e3329 = phi_8570_;
                                                    phi_8571_ = _e3327;
                                                    phi_8572_ = _e3329;
                                                } else {
                                                    phi_8571_ = bool();
                                                    phi_8572_ = true;
                                                }
                                                let _e3331 = phi_8571_;
                                                let _e3333 = phi_8572_;
                                                let _e3334 = select(_e3331, false, _e3333);
                                                if _e3334 {
                                                    phi_8596_ = true;
                                                } else {
                                                    if _e3309 {
                                                        phi_8595_ = false;
                                                    } else {
                                                        if _e2927 {
                                                            phi_8594_ = true;
                                                        } else {
                                                            if _e2880 {
                                                                phi_8593_ = true;
                                                            } else {
                                                                phi_8593_ = (_e2680 != 0f);
                                                            }
                                                            let _e3337 = phi_8593_;
                                                            phi_8594_ = _e3337;
                                                        }
                                                        let _e3339 = phi_8594_;
                                                        phi_8595_ = _e3339;
                                                    }
                                                    let _e3341 = phi_8595_;
                                                    phi_8596_ = _e3341;
                                                }
                                                let _e3343 = phi_8596_;
                                                if _e3343 {
                                                    if _e3309 {
                                                        let _e3345 = select(_e2858, _e2863, (_e3063 <= 0f));
                                                        let _e3346 = (_e2890.x - _e3345);
                                                        let _e3349 = (_e3346 / (_e3346 - (_e3063 - _e3345)));
                                                        let _e3363 = (_e3349 - ((_e3346 + (_e3349 * (_e2968 + (_e3349 * (_e3075 + (_e3349 * _e3083)))))) / (_e2968 + (_e3349 * ((2f * _e3075) + ((3f * _e3349) * _e3083))))));
                                                        let _e3365 = select(_e3363, 0f, (_e3363 < 0f));
                                                        let _e3367 = select(_e3365, 1f, (_e3365 > 1f));
                                                        phi_8663_ = (_e2890 + vec4<f32>(((_e2968 + ((_e3075 + (_e3083 * _e3367)) * _e3367)) * _e3367), ((_e2970 + ((_e3076 + (_e3084 * _e3367)) * _e3367)) * _e3367), ((_e2972 + ((_e3077 + (_e3085 * _e3367)) * _e3367)) * _e3367), ((_e2974 + ((_e3078 + (_e3086 * _e3367)) * _e3367)) * _e3367)));
                                                        phi_8664_ = _e3367;
                                                    } else {
                                                        phi_8663_ = _e3066;
                                                        phi_8664_ = 1f;
                                                    }
                                                    let _e3391 = phi_8663_;
                                                    let _e3393 = phi_8664_;
                                                    let _e3394 = (0.11270166f * _e3393);
                                                    let _e3405 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3394)) * _e3394)) * _e3394));
                                                    let _e3412 = (2f * _e2808);
                                                    let _e3413 = (_e2680 * _e2797);
                                                    let _e3417 = ((_e3405 * (_e3412 - (_e3413 * _e3405))) / ((1f - (_e2702 * _e3405)) * (1f - (_e2703 * _e3405))));
                                                    let _e3418 = (_e2680 * (_e2890.w + ((_e2974 + ((_e3078 + (_e3086 * _e3394)) * _e3394)) * _e3394)));
                                                    let _e3428 = (0.5f * _e3393);
                                                    let _e3439 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3428)) * _e3428)) * _e3428));
                                                    let _e3449 = ((_e3439 * (_e3412 - (_e3413 * _e3439))) / ((1f - (_e2702 * _e3439)) * (1f - (_e2703 * _e3439))));
                                                    let _e3450 = (_e2680 * (_e2890.w + ((_e2974 + ((_e3078 + (_e3086 * _e3428)) * _e3428)) * _e3428)));
                                                    let _e3461 = (0.88729835f * _e3393);
                                                    let _e3472 = (_e2890.x + ((_e2968 + ((_e3075 + (_e3083 * _e3461)) * _e3461)) * _e3461));
                                                    let _e3482 = ((_e3472 * (_e3412 - (_e3413 * _e3472))) / ((1f - (_e2702 * _e3472)) * (1f - (_e2703 * _e3472))));
                                                    let _e3483 = (_e2680 * (_e2890.w + ((_e2974 + ((_e3078 + (_e3086 * _e3461)) * _e3461)) * _e3461)));
                                                    let _e3502 = (_e2966 * _e3393);
                                                    let _e3503 = (_e3502 * 0.055555556f);
                                                    let _e3504 = ((((_e2680 * (_e3417 + _e3482)) * 5f) + ((_e2680 * _e3449) * 8f)) * _e3503);
                                                    let _e3505 = ((((((_e2808 * ((1f / (_e3405 * _e3405)) + (_e3418 * _e3418))) + ((2f / _e3405) * (_e2808 + _e3417))) + ((_e2808 * ((1f / (_e3472 * _e3472)) + (_e3483 * _e3483))) + ((2f / _e3472) * (_e2808 + _e3482)))) * 5f) + (((_e2808 * ((1f / (_e3439 * _e3439)) + (_e3450 * _e3450))) + ((2f / _e3439) * (_e2808 + _e3449))) * 8f)) * _e3503);
                                                    if _e3334 {
                                                        let _e3511 = global_1.member.member_5[3u];
                                                        let _e3512 = (4.8f * _e3511);
                                                        let _e3514 = (6.5f + (1.4f * _e2857));
                                                        let _e3515 = (3.6f * _e3514);
                                                        if (_e2862 != _e2862) {
                                                            phi_20290_ = true;
                                                        } else {
                                                            phi_20290_ = (_e3515 <= _e2862);
                                                        }
                                                        let _e3519 = phi_20290_;
                                                        let _e3520 = select(_e2862, _e3515, _e3519);
                                                        let _e3521 = (1f / _e3520);
                                                        let _e3525 = global_1.member.member_5[2u];
                                                        if (_e3525 <= 0f) {
                                                            phi_9963_ = vec4<f32>();
                                                            phi_9964_ = true;
                                                            phi_9965_ = false;
                                                        } else {
                                                            if (_e3301.w >= 0.99999f) {
                                                                phi_9960_ = vec4<f32>();
                                                                phi_9961_ = true;
                                                                phi_9962_ = false;
                                                            } else {
                                                                let _e3530 = (_e2890.w != _e2890.w);
                                                                if _e3530 {
                                                                    phi_20305_ = true;
                                                                } else {
                                                                    phi_20305_ = (_e3391.w <= _e2890.w);
                                                                }
                                                                let _e3533 = phi_20305_;
                                                                if (select(_e2890.w, _e3391.w, _e3533) >= _e3512) {
                                                                    phi_9957_ = vec4<f32>();
                                                                    phi_9958_ = true;
                                                                    phi_9959_ = false;
                                                                } else {
                                                                    if _e3530 {
                                                                        phi_20320_ = true;
                                                                    } else {
                                                                        phi_20320_ = (_e3391.w >= _e2890.w);
                                                                    }
                                                                    let _e3538 = phi_20320_;
                                                                    let _e3540 = (_e3511 * -4.8f);
                                                                    if (select(_e2890.w, _e3391.w, _e3538) <= _e3540) {
                                                                        phi_9954_ = vec4<f32>();
                                                                        phi_9955_ = true;
                                                                        phi_9956_ = false;
                                                                    } else {
                                                                        let _e3543 = (_e2890.x != _e2890.x);
                                                                        if _e3543 {
                                                                            phi_20335_ = true;
                                                                        } else {
                                                                            phi_20335_ = (_e3391.x <= _e2890.x);
                                                                        }
                                                                        let _e3546 = phi_20335_;
                                                                        if (select(_e2890.x, _e3391.x, _e3546) >= _e2858) {
                                                                            phi_9951_ = vec4<f32>();
                                                                            phi_9952_ = true;
                                                                            phi_9953_ = false;
                                                                        } else {
                                                                            if _e3543 {
                                                                                phi_20350_ = true;
                                                                            } else {
                                                                                phi_20350_ = (_e3391.x >= _e2890.x);
                                                                            }
                                                                            let _e3551 = phi_20350_;
                                                                            let _e3553 = (select(_e2890.x, _e3391.x, _e3551) <= _e3521);
                                                                            if _e3553 {
                                                                                phi_9949_ = vec4<f32>();
                                                                                phi_9950_ = false;
                                                                            } else {
                                                                                let _e3554 = (_e3391.x - _e2890.x);
                                                                                let _e3556 = (_e3391.y - _e2890.y);
                                                                                let _e3558 = (_e3391.z - _e2890.z);
                                                                                let _e3559 = (_e3391.w - _e2890.w);
                                                                                if (_e3554 == 0f) {
                                                                                    phi_8883_ = vec2<f32>(0f, 1f);
                                                                                } else {
                                                                                    let _e3562 = ((_e3521 - _e2890.x) / _e3554);
                                                                                    let _e3564 = ((_e2858 - _e2890.x) / _e3554);
                                                                                    let _e3565 = (_e3562 != _e3562);
                                                                                    if _e3565 {
                                                                                        phi_20365_ = true;
                                                                                    } else {
                                                                                        phi_20365_ = (_e3564 <= _e3562);
                                                                                    }
                                                                                    let _e3568 = phi_20365_;
                                                                                    let _e3569 = select(_e3562, _e3564, _e3568);
                                                                                    if (_e3569 != _e3569) {
                                                                                        phi_20380_ = true;
                                                                                    } else {
                                                                                        phi_20380_ = (0f >= _e3569);
                                                                                    }
                                                                                    let _e3573 = phi_20380_;
                                                                                    if _e3565 {
                                                                                        phi_20395_ = true;
                                                                                    } else {
                                                                                        phi_20395_ = (_e3564 >= _e3562);
                                                                                    }
                                                                                    let _e3577 = phi_20395_;
                                                                                    let _e3578 = select(_e3562, _e3564, _e3577);
                                                                                    if (_e3578 != _e3578) {
                                                                                        phi_20410_ = true;
                                                                                    } else {
                                                                                        phi_20410_ = (1f <= _e3578);
                                                                                    }
                                                                                    let _e3582 = phi_20410_;
                                                                                    phi_8883_ = vec2<f32>(select(_e3569, 0f, _e3573), select(_e3578, 1f, _e3582));
                                                                                }
                                                                                let _e3586 = phi_8883_;
                                                                                if (_e3559 == 0f) {
                                                                                    phi_8902_ = vec2<f32>(0f, 1f);
                                                                                } else {
                                                                                    let _e3591 = ((_e3540 - _e2890.w) / _e3559);
                                                                                    let _e3593 = ((_e3512 - _e2890.w) / _e3559);
                                                                                    let _e3594 = (_e3591 != _e3591);
                                                                                    if _e3594 {
                                                                                        phi_20425_ = true;
                                                                                    } else {
                                                                                        phi_20425_ = (_e3593 <= _e3591);
                                                                                    }
                                                                                    let _e3597 = phi_20425_;
                                                                                    let _e3598 = select(_e3591, _e3593, _e3597);
                                                                                    if (_e3598 != _e3598) {
                                                                                        phi_20440_ = true;
                                                                                    } else {
                                                                                        phi_20440_ = (0f >= _e3598);
                                                                                    }
                                                                                    let _e3602 = phi_20440_;
                                                                                    if _e3594 {
                                                                                        phi_20455_ = true;
                                                                                    } else {
                                                                                        phi_20455_ = (_e3593 >= _e3591);
                                                                                    }
                                                                                    let _e3606 = phi_20455_;
                                                                                    let _e3607 = select(_e3591, _e3593, _e3606);
                                                                                    if (_e3607 != _e3607) {
                                                                                        phi_20470_ = true;
                                                                                    } else {
                                                                                        phi_20470_ = (1f <= _e3607);
                                                                                    }
                                                                                    let _e3611 = phi_20470_;
                                                                                    phi_8902_ = vec2<f32>(select(_e3598, 0f, _e3602), select(_e3607, 1f, _e3611));
                                                                                }
                                                                                let _e3615 = phi_8902_;
                                                                                if (_e3586.x != _e3586.x) {
                                                                                    phi_20485_ = true;
                                                                                } else {
                                                                                    phi_20485_ = (_e3615.x >= _e3586.x);
                                                                                }
                                                                                let _e3621 = phi_20485_;
                                                                                let _e3622 = select(_e3586.x, _e3615.x, _e3621);
                                                                                if (_e3586.y != _e3586.y) {
                                                                                    phi_20500_ = true;
                                                                                } else {
                                                                                    phi_20500_ = (_e3615.y <= _e3586.y);
                                                                                }
                                                                                let _e3626 = phi_20500_;
                                                                                let _e3627 = select(_e3586.y, _e3615.y, _e3626);
                                                                                if (_e3627 <= _e3622) {
                                                                                    phi_9944_ = vec4<f32>();
                                                                                    phi_9945_ = true;
                                                                                } else {
                                                                                    let _e3629 = (_e2809 * _e3502);
                                                                                    let _e3630 = (_e2797 * _e3502);
                                                                                    let _e3631 = (_e2890.x + _e3391.x);
                                                                                    let _e3633 = (_e3631 * 0.5f);
                                                                                    let _e3634 = ((_e2890.w + _e3391.w) * 0.5f);
                                                                                    let _e3640 = (_e3629 * _e3629);
                                                                                    let _e3643 = ((((_e3556 * _e3556) + (_e3558 * _e3558)) + (_e3559 * _e3559)) - ((_e3640 * _e3634) * _e3634));
                                                                                    let _e3645 = (_e3643 - (_e3630 * _e3630));
                                                                                    let _e3646 = (_e3630 - _e3629);
                                                                                    let _e3658 = ((_e3631 * 0.25f) * ((_e3640 - _e3643) + (_e3633 * ((3f * (_e3645 + (_e3646 * _e3646))) - (((_e2804 * _e2680) * _e3645) * _e3633)))));
                                                                                    let _e3659 = (_e3627 - _e3622);
                                                                                    let _e3661 = (_e3622 + (0.5f * _e3659));
                                                                                    let _e3667 = ((_e2890.x + (_e3554 * _e3661)) - ((_e3658 * _e3661) * (1f - _e3661)));
                                                                                    if (_e3521 <= _e2858) {
                                                                                    } else {
                                                                                        phi_26004_ = true;
                                                                                        phi_12394_ = bool();
                                                                                        phi_12393_ = bool();
                                                                                        phi_12392_ = bool();
                                                                                        phi_12391_ = bool();
                                                                                        phi_12390_ = bool();
                                                                                        phi_12389_ = vec4<f32>();
                                                                                        phi_12388_ = vec4<f32>();
                                                                                        phi_12387_ = vec2<f32>();
                                                                                        phi_12386_ = f32();
                                                                                        phi_12385_ = f32();
                                                                                        phi_12384_ = f32();
                                                                                        phi_12383_ = f32();
                                                                                        phi_12382_ = f32();
                                                                                        phi_12381_ = f32();
                                                                                        phi_12380_ = f32();
                                                                                        phi_12379_ = f32();
                                                                                        phi_12378_ = f32();
                                                                                        phi_12377_ = f32();
                                                                                        phi_12376_ = f32();
                                                                                        phi_12375_ = f32();
                                                                                        phi_12374_ = f32();
                                                                                        phi_12373_ = f32();
                                                                                        break;
                                                                                    }
                                                                                    let _e3670 = select(_e3667, _e3521, (_e3667 < _e3521));
                                                                                    let _e3673 = (1f / select(_e3670, _e2858, (_e3670 > _e2858)));
                                                                                    if (_e3673 < 8f) {
                                                                                        if (_e3673 < 4f) {
                                                                                            let _e3818 = global_1.member.member_6[0u];
                                                                                            let _e3822 = global_1.member.member_6[1u];
                                                                                            let _e3824 = ((_e3673 - 2f) * 0.5f);
                                                                                            if (_e3824 != _e3824) {
                                                                                                phi_20515_ = true;
                                                                                            } else {
                                                                                                phi_20515_ = (0f >= _e3824);
                                                                                            }
                                                                                            let _e3828 = phi_20515_;
                                                                                            let _e3829 = select(_e3824, 0f, _e3828);
                                                                                            let _e3830 = (1f - _e3829);
                                                                                            phi_9052_ = vec4<f32>(((_e3818.x * _e3830) + (_e3822.x * _e3829)), ((_e3818.y * _e3830) + (_e3822.y * _e3829)), ((_e3818.z * _e3830) + (_e3822.z * _e3829)), ((_e3818.w * _e3830) + (_e3822.w * _e3829)));
                                                                                        } else {
                                                                                            let _e3786 = global_1.member.member_6[1u];
                                                                                            let _e3790 = global_1.member.member_6[2u];
                                                                                            let _e3792 = ((_e3673 - 4f) * 0.25f);
                                                                                            let _e3793 = (1f - _e3792);
                                                                                            phi_9052_ = vec4<f32>(((_e3786.x * _e3793) + (_e3790.x * _e3792)), ((_e3786.y * _e3793) + (_e3790.y * _e3792)), ((_e3786.z * _e3793) + (_e3790.z * _e3792)), ((_e3786.w * _e3793) + (_e3790.w * _e3792)));
                                                                                        }
                                                                                        let _e3853 = phi_9052_;
                                                                                        phi_9154_ = _e3853;
                                                                                    } else {
                                                                                        if (_e3673 < 16f) {
                                                                                            let _e3751 = global_1.member.member_6[2u];
                                                                                            let _e3755 = global_1.member.member_6[3u];
                                                                                            let _e3757 = ((_e3673 - 8f) * 0.125f);
                                                                                            let _e3758 = (1f - _e3757);
                                                                                            phi_9153_ = vec4<f32>(((_e3751.x * _e3758) + (_e3755.x * _e3757)), ((_e3751.y * _e3758) + (_e3755.y * _e3757)), ((_e3751.z * _e3758) + (_e3755.z * _e3757)), ((_e3751.w * _e3758) + (_e3755.w * _e3757)));
                                                                                        } else {
                                                                                            if (_e3673 < 32f) {
                                                                                                let _e3717 = global_1.member.member_6[3u];
                                                                                                let _e3721 = global_1.member.member_6[4u];
                                                                                                let _e3723 = ((_e3673 - 16f) * 0.0625f);
                                                                                                let _e3724 = (1f - _e3723);
                                                                                                phi_9152_ = vec4<f32>(((_e3717.x * _e3724) + (_e3721.x * _e3723)), ((_e3717.y * _e3724) + (_e3721.y * _e3723)), ((_e3717.z * _e3724) + (_e3721.z * _e3723)), ((_e3717.w * _e3724) + (_e3721.w * _e3723)));
                                                                                            } else {
                                                                                                let _e3680 = global_1.member.member_6[4u];
                                                                                                let _e3684 = global_1.member.member_6[5u];
                                                                                                let _e3686 = ((_e3673 - 32f) * 0.03125f);
                                                                                                if (_e3686 != _e3686) {
                                                                                                    phi_20530_ = true;
                                                                                                } else {
                                                                                                    phi_20530_ = (1f <= _e3686);
                                                                                                }
                                                                                                let _e3690 = phi_20530_;
                                                                                                let _e3691 = select(_e3686, 1f, _e3690);
                                                                                                let _e3692 = (1f - _e3691);
                                                                                                phi_9152_ = vec4<f32>(((_e3680.x * _e3692) + (_e3684.x * _e3691)), ((_e3680.y * _e3692) + (_e3684.y * _e3691)), ((_e3680.z * _e3692) + (_e3684.z * _e3691)), ((_e3680.w * _e3692) + (_e3684.w * _e3691)));
                                                                                            }
                                                                                            let _e3747 = phi_9152_;
                                                                                            phi_9153_ = _e3747;
                                                                                        }
                                                                                        let _e3781 = phi_9153_;
                                                                                        phi_9154_ = _e3781;
                                                                                    }
                                                                                    let _e3855 = phi_9154_;
                                                                                    let _e3857 = (_e3511 * _e3855.y);
                                                                                    let _e3860 = ((_e2890.w + (_e3622 * _e3559)) / _e3857);
                                                                                    let _e3862 = ((_e3559 * _e3659) / _e3857);
                                                                                    let _e3863 = (_e3860 + _e3862);
                                                                                    let _e3864 = (_e3860 != _e3860);
                                                                                    if _e3864 {
                                                                                        phi_20545_ = true;
                                                                                    } else {
                                                                                        phi_20545_ = (_e3863 <= _e3860);
                                                                                    }
                                                                                    let _e3867 = phi_20545_;
                                                                                    if (select(_e3860, _e3863, _e3867) >= 4f) {
                                                                                        phi_9934_ = vec4<f32>();
                                                                                        phi_9935_ = true;
                                                                                        phi_9936_ = false;
                                                                                    } else {
                                                                                        if _e3864 {
                                                                                            phi_20560_ = true;
                                                                                        } else {
                                                                                            phi_20560_ = (_e3863 >= _e3860);
                                                                                        }
                                                                                        let _e3872 = phi_20560_;
                                                                                        let _e3874 = (select(_e3860, _e3863, _e3872) <= -4f);
                                                                                        if _e3874 {
                                                                                            phi_9932_ = vec4<f32>();
                                                                                            phi_9933_ = false;
                                                                                        } else {
                                                                                            if (_e3862 == 0f) {
                                                                                                phi_9193_ = vec2<f32>(0f, 1f);
                                                                                            } else {
                                                                                                let _e3877 = ((-4f - _e3860) / _e3862);
                                                                                                let _e3879 = ((4f - _e3860) / _e3862);
                                                                                                let _e3880 = (_e3877 != _e3877);
                                                                                                if _e3880 {
                                                                                                    phi_20575_ = true;
                                                                                                } else {
                                                                                                    phi_20575_ = (_e3879 <= _e3877);
                                                                                                }
                                                                                                let _e3883 = phi_20575_;
                                                                                                let _e3884 = select(_e3877, _e3879, _e3883);
                                                                                                if (_e3884 != _e3884) {
                                                                                                    phi_20590_ = true;
                                                                                                } else {
                                                                                                    phi_20590_ = (0f >= _e3884);
                                                                                                }
                                                                                                let _e3888 = phi_20590_;
                                                                                                if _e3880 {
                                                                                                    phi_20605_ = true;
                                                                                                } else {
                                                                                                    phi_20605_ = (_e3879 >= _e3877);
                                                                                                }
                                                                                                let _e3892 = phi_20605_;
                                                                                                let _e3893 = select(_e3877, _e3879, _e3892);
                                                                                                if (_e3893 != _e3893) {
                                                                                                    phi_20620_ = true;
                                                                                                } else {
                                                                                                    phi_20620_ = (1f <= _e3893);
                                                                                                }
                                                                                                let _e3897 = phi_20620_;
                                                                                                phi_9193_ = vec2<f32>(select(_e3884, 0f, _e3888), select(_e3893, 1f, _e3897));
                                                                                            }
                                                                                            let _e3901 = phi_9193_;
                                                                                            let _e3905 = (_e3622 + (_e3659 * _e3901.x));
                                                                                            let _e3907 = (_e3659 * (_e3901.y - _e3901.x));
                                                                                            let _e3909 = (_e3860 + (_e3862 * _e3901.x));
                                                                                            let _e3911 = ((_e3559 * _e3907) / _e3857);
                                                                                            let _e3912 = (_e3909 + _e3911);
                                                                                            let _e3913 = function_6(_e3909, _e3912, 0.19f);
                                                                                            let _e3916 = (_e3913.x * 0.21f);
                                                                                            let _e3918 = function_6(_e3909, _e3912, 0.77f);
                                                                                            let _e3923 = function_6(_e3909, _e3912, 1.85f);
                                                                                            let _e3926 = (_e3923.x * 0.053f);
                                                                                            let _e3930 = ((_e3916 + (_e3918.x * 0.19f)) + _e3926);
                                                                                            if (_e3930 <= 0.000001f) {
                                                                                                phi_9927_ = vec4<f32>();
                                                                                                phi_9928_ = true;
                                                                                            } else {
                                                                                                let _e3933 = ((((_e3913.y * 0.21f) + (_e3918.y * 0.19f)) + (_e3923.y * 0.053f)) / _e3930);
                                                                                                let _e3935 = select(_e3933, 0f, (_e3933 < 0f));
                                                                                                let _e3939 = (_e3905 + (_e3907 * select(_e3935, 1f, (_e3935 > 1f))));
                                                                                                let _e3947 = (_e2890.w + (_e3559 * _e3939));
                                                                                                let _e3951 = ((_e2890.x + (_e3554 * _e3939)) - ((_e3658 * _e3939) * (1f - _e3939)));
                                                                                                if (_e3951 <= _e3521) {
                                                                                                    phi_9917_ = vec4<f32>();
                                                                                                    phi_9918_ = true;
                                                                                                    phi_9919_ = false;
                                                                                                } else {
                                                                                                    let _e3953 = (_e3951 >= _e2858);
                                                                                                    if _e3953 {
                                                                                                        phi_9915_ = vec4<f32>();
                                                                                                        phi_9916_ = false;
                                                                                                    } else {
                                                                                                        let _e3954 = (1f / _e3951);
                                                                                                        let _e3955 = (_e3954 / _e3514);
                                                                                                        let _e3957 = ((_e3955 * _e3955) * _e3955);
                                                                                                        let _e3960 = (5f * (1f - (_e3954 / _e3520)));
                                                                                                        let _e3962 = select(_e3960, 0f, (_e3960 < 0f));
                                                                                                        let _e3964 = select(_e3962, 1f, (_e3962 > 1f));
                                                                                                        let _e3969 = (_e2857 * _e3951);
                                                                                                        let _e3971 = (16f * (1f - _e3969));
                                                                                                        if (_e3971 != _e3971) {
                                                                                                            phi_20641_ = true;
                                                                                                        } else {
                                                                                                            phi_20641_ = (1f <= _e3971);
                                                                                                        }
                                                                                                        let _e3975 = phi_20641_;
                                                                                                        let _e3976 = select(_e3971, 1f, _e3975);
                                                                                                        let _e3984 = ((((_e3964 * _e3964) * (3f - (2f * _e3964))) * ((_e3976 * _e3976) * (3f - (2f * _e3976)))) / (1f + (_e3957 * _e3957)));
                                                                                                        let _e3986 = (_e3951 * sqrt(_e3951));
                                                                                                        let _e3987 = (_e2680 * _e3986);
                                                                                                        let _e3988 = (1f + _e3987);
                                                                                                        let _e3989 = (_e3986 / _e3988);
                                                                                                        let _e3990 = (_e3947 * _e3947);
                                                                                                        let _e3992 = ((_e2694 * _e3951) * _e3951);
                                                                                                        let _e3994 = (1f + (_e3992 * _e3990));
                                                                                                        let _e3996 = (1f + (_e3987 * _e3990));
                                                                                                        let _e3999 = (1f - _e3990);
                                                                                                        let _e4006 = ((_e3988 * _e3988) - (_e3951 * (((1f + _e3992) * _e3999) + (((2f * _e3996) * _e3996) / _e3994))));
                                                                                                        if (_e4006 != _e4006) {
                                                                                                            phi_20662_ = true;
                                                                                                        } else {
                                                                                                            phi_20662_ = (0.00000001f >= _e4006);
                                                                                                        }
                                                                                                        let _e4013 = phi_20662_;
                                                                                                        let _e4016 = (((_e2808 * _e3988) - (_e2797 * _e3986)) / sqrt(select(_e4006, 0.00000001f, _e4013)));
                                                                                                        let _e4018 = (_e3525 * _e3855.x);
                                                                                                        let _e4026 = ((((((_e4018 * _e3930) * _e3984) * _e4016) * _e3994) * _e3954) * ((_e3502 * _e3907) / _e3857));
                                                                                                        let _e4027 = (_e4026 <= 0.000001f);
                                                                                                        if _e4027 {
                                                                                                            phi_9914_ = vec4<f32>();
                                                                                                        } else {
                                                                                                            let _e4031 = (_e2882.y + (_e3505 * _e3939));
                                                                                                            let _e4033 = ((_e643 * _e4031) * _e3951);
                                                                                                            let _e4039 = (((_e3554 + (_e3658 * ((2f * _e3939) - 1f))) * _e3907) * _e3954);
                                                                                                            let _e4044 = ((((_e3630 / _e3999) + _e3504) - (_e3989 * _e3505)) * _e3907);
                                                                                                            let _e4045 = (_e3947 / _e3857);
                                                                                                            let _e4047 = (0.42f + abs(_e4045));
                                                                                                            let _e4064 = sqrt(((_e4033 * _e4033) + ((((0.085f * (((_e4039 * _e4039) + ((0.028f * _e4044) * _e4044)) + ((0.00024f * _e3911) * _e3911))) * _e4047) * _e4047) / ((_e4047 * _e4047) + (_e3911 * _e3911)))));
                                                                                                            let _e4067 = ((_e2857 * sqrt(_e2857)) + _e2680);
                                                                                                            let _e4068 = (8.5f * _e4067);
                                                                                                            let _e4072 = global_1.member.member[3u];
                                                                                                            let _e4074 = ((_e4072 - _e4031) / _e4068);
                                                                                                            let _e4075 = floor(_e4074);
                                                                                                            let _e4076 = (_e4074 - _e4075);
                                                                                                            let _e4078 = ((2f * _e4076) - 0.5f);
                                                                                                            let _e4080 = select(_e4078, 0f, (_e4078 < 0f));
                                                                                                            let _e4082 = select(_e4080, 1f, (_e4080 > 1f));
                                                                                                            let _e4086 = ((_e4082 * _e4082) * (3f - (2f * _e4082)));
                                                                                                            let _e4087 = (_e3989 * _e4068);
                                                                                                            let _e4091 = global_1.member.member_1[3u];
                                                                                                            let _e4095 = (((_e4091 + atan2((_e2890.z + (_e3558 * _e3939)), (_e2890.y + (_e3556 * _e3939)))) - (_e2882.x + (_e3504 * _e3939))) * 0.15915494f);
                                                                                                            let _e4097 = (_e4095 - floor(_e4095));
                                                                                                            let _e4098 = log(_e3969);
                                                                                                            if (_e4086 < 1f) {
                                                                                                                let _e4100 = (_e4075 * 0.618034f);
                                                                                                                let _e4106 = function_8(((3.1f * (_e4100 - floor(_e4100))) - _e4098), _e4097, _e4045, (_e4087 * _e4076), _e4064);
                                                                                                                phi_9448_ = (_e4106 * (1f - _e4086));
                                                                                                            } else {
                                                                                                                phi_9448_ = vec2<f32>(0f, 0f);
                                                                                                            }
                                                                                                            let _e4110 = phi_9448_;
                                                                                                            if (_e4086 > 0f) {
                                                                                                                let _e4113 = ((_e4075 + 1f) * 0.618034f);
                                                                                                                let _e4120 = function_8(((3.1f * (_e4113 - floor(_e4113))) - _e4098), _e4097, _e4045, (_e4087 * (_e4076 - 1f)), _e4064);
                                                                                                                phi_9471_ = vec2<f32>((_e4110.x + (_e4120.x * _e4086)), (_e4110.y + (_e4120.y * _e4086)));
                                                                                                            } else {
                                                                                                                phi_9471_ = _e4110;
                                                                                                            }
                                                                                                            let _e4131 = phi_9471_;
                                                                                                            let _e4138 = sqrt((1f - ((2f * _e4086) * (1f - _e4086))));
                                                                                                            let _e4139 = (_e4131.x / _e4138);
                                                                                                            let _e4142 = exp2((3.65f * _e4139));
                                                                                                            let _e4146 = (0.12f + (_e4142 / (1f + (0.24f * _e4142))));
                                                                                                            let _e4148 = ((0.32f * _e4026) * _e4146);
                                                                                                            let _e4149 = (_e3916 / _e3930);
                                                                                                            let _e4158 = (_e3855.w * exp2((((2.4f + (1.05f * _e3855.w)) * (_e4131.y / _e4138)) + (0.85f * _e4139))));
                                                                                                            let _e4161 = (_e4158 / (1f + (0.25f * _e4158)));
                                                                                                            let _e4173 = (1f - sqrt(_e3969));
                                                                                                            if (_e4173 != _e4173) {
                                                                                                                phi_20704_ = true;
                                                                                                            } else {
                                                                                                                phi_20704_ = (0f >= _e4173);
                                                                                                            }
                                                                                                            let _e4177 = phi_20704_;
                                                                                                            let _e4184 = (((_e3855.z * sqrt(sqrt(((((17.651384f * _e3969) * _e3969) * _e3969) * select(_e4173, 0f, _e4177))))) * (((0.82f + (0.18f * _e4149)) + (0.23f * (_e3926 / _e3930))) + (0.115f * _e4161))) / _e4016);
                                                                                                            let _e4189 = ((0.32f + (0.38f * _e4149)) * (0.15f + (1.13f * _e4161)));
                                                                                                            if (_e4184 != _e4184) {
                                                                                                                phi_20719_ = true;
                                                                                                            } else {
                                                                                                                phi_20719_ = (1.85f <= _e4184);
                                                                                                            }
                                                                                                            let _e4193 = phi_20719_;
                                                                                                            let _e4195 = function_2(select(_e4184, 1.85f, _e4193));
                                                                                                            let _e4197 = (_e4195.x * _e4189);
                                                                                                            let _e4199 = (_e4195.y * _e4189);
                                                                                                            let _e4201 = (_e4195.z * _e4189);
                                                                                                            if (_e3909 > 0f) {
                                                                                                                phi_9543_ = (_e3912 > 0f);
                                                                                                            } else {
                                                                                                                phi_9543_ = true;
                                                                                                            }
                                                                                                            let _e4206 = phi_9543_;
                                                                                                            if _e4206 {
                                                                                                                if (_e3909 < 0f) {
                                                                                                                    phi_9556_ = (_e3912 < 0f);
                                                                                                                } else {
                                                                                                                    phi_9556_ = true;
                                                                                                                }
                                                                                                                let _e4211 = phi_9556_;
                                                                                                                if _e4211 {
                                                                                                                    let _e4216 = ((1f - _e3301.w) * (1f - exp2((-1.442695f * _e4148))));
                                                                                                                    phi_9583_ = vec4<f32>((_e3301.x + (_e4197 * _e4216)), (_e3301.y + (_e4199 * _e4216)), (_e3301.z + (_e4201 * _e4216)), (_e3301.w + _e4216));
                                                                                                                } else {
                                                                                                                    phi_9583_ = vec4<f32>();
                                                                                                                }
                                                                                                                let _e4229 = phi_9583_;
                                                                                                                phi_9585_ = _e4229;
                                                                                                                phi_9586_ = !(_e4211);
                                                                                                            } else {
                                                                                                                phi_9585_ = vec4<f32>();
                                                                                                                phi_9586_ = true;
                                                                                                            }
                                                                                                            let _e4232 = phi_9585_;
                                                                                                            let _e4234 = phi_9586_;
                                                                                                            if _e4234 {
                                                                                                                let _e4236 = (_e3909 / -(_e3911));
                                                                                                                let _e4238 = select(_e4236, 0f, (_e4236 < 0f));
                                                                                                                let _e4240 = select(_e4238, 1f, (_e4238 > 1f));
                                                                                                                let _e4242 = (_e3905 + (_e3907 * _e4240));
                                                                                                                let _e4248 = ((1f - _e3301.w) * (1f - exp2(((-1.442695f * _e4240) * _e4148))));
                                                                                                                let _e4253 = (_e3301.x + (_e4197 * _e4248));
                                                                                                                let _e4255 = (_e3301.y + (_e4199 * _e4248));
                                                                                                                let _e4257 = (_e3301.z + (_e4201 * _e4248));
                                                                                                                let _e4258 = (_e3301.w + _e4248);
                                                                                                                let _e4259 = vec4<f32>(_e4253, _e4255, _e4257, _e4258);
                                                                                                                let _e4269 = ((_e2890.x + (_e3554 * _e4242)) - ((_e3658 * _e4242) * (1f - _e4242)));
                                                                                                                if (_e4269 > _e3521) {
                                                                                                                    if (_e4269 < _e2858) {
                                                                                                                        let _e4277 = (_e4269 * sqrt(_e4269));
                                                                                                                        let _e4281 = ((1f - (3f * _e4269)) + (_e2804 * _e4277));
                                                                                                                        if (_e4281 != _e4281) {
                                                                                                                            phi_20734_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20734_ = (0f >= _e4281);
                                                                                                                        }
                                                                                                                        let _e4285 = phi_20734_;
                                                                                                                        let _e4291 = (sqrt(select(_e4281, 0f, _e4285)) / (_e2808 + ((_e2809 - _e2797) * _e4277)));
                                                                                                                        let _e4292 = (1f / _e4269);
                                                                                                                        let _e4295 = ((_e4091 + atan2((_e2890.z + (_e3558 * _e4242)), (_e2890.y + (_e3556 * _e4242)))) - (_e2882.x + (_e3504 * _e4242)));
                                                                                                                        let _e4300 = (((abs(_e3559) * _e4269) * _e4291) / _e3502);
                                                                                                                        let _e4302 = select(_e4300, 0.08f, (_e4300 < 0.08f));
                                                                                                                        let _e4313 = (_e2857 / _e4292);
                                                                                                                        let _e4318 = (1f - sqrt(_e4313));
                                                                                                                        if (_e4318 != _e4318) {
                                                                                                                            phi_20758_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20758_ = (0f >= _e4318);
                                                                                                                        }
                                                                                                                        let _e4322 = phi_20758_;
                                                                                                                        let _e4328 = ((_e2684 * _e2689) * cos((_e4295 - _e4091)));
                                                                                                                        let _e4329 = (_e2684 * _e2690);
                                                                                                                        let _e4333 = (_e2707 + (_e4292 * (_e4292 - (2f * _e4328))));
                                                                                                                        if (_e4333 != _e4333) {
                                                                                                                            phi_20773_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20773_ = (0.0001f >= _e4333);
                                                                                                                        }
                                                                                                                        let _e4337 = phi_20773_;
                                                                                                                        let _e4338 = select(_e4333, 0.0001f, _e4337);
                                                                                                                        let _e4339 = (_e4292 - _e4328);
                                                                                                                        let _e4349 = ((_e643 * sqrt((_e4338 * (1f + ((_e4339 * _e4339) / ((_e4329 * _e4329) + (0.095f * _e4338))))))) / _e4292);
                                                                                                                        let _e4350 = (7.5f * _e4067);
                                                                                                                        let _e4352 = ((_e4072 - (_e2882.y + (_e3505 * _e4242))) / _e4350);
                                                                                                                        let _e4353 = floor(_e4352);
                                                                                                                        let _e4354 = (_e4352 - _e4353);
                                                                                                                        let _e4356 = ((2f * _e4354) - 0.5f);
                                                                                                                        if (_e4356 != _e4356) {
                                                                                                                            phi_20792_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20792_ = (0f >= _e4356);
                                                                                                                        }
                                                                                                                        let _e4360 = phi_20792_;
                                                                                                                        let _e4361 = select(_e4356, 0f, _e4360);
                                                                                                                        if (_e4361 != _e4361) {
                                                                                                                            phi_20807_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20807_ = (1f <= _e4361);
                                                                                                                        }
                                                                                                                        let _e4365 = phi_20807_;
                                                                                                                        let _e4366 = select(_e4361, 1f, _e4365);
                                                                                                                        let _e4370 = ((_e4366 * _e4366) * (3f - (2f * _e4366)));
                                                                                                                        let _e4374 = (_e4350 / ((_e4292 * sqrt(_e4292)) + _e2680));
                                                                                                                        let _e4376 = log((_e4292 / _e2857));
                                                                                                                        let _e4381 = ((_e4295 - (6.2831855f * floor((_e4295 * 0.15915494f)))) * 0.15915494f);
                                                                                                                        if (_e4370 < 1f) {
                                                                                                                            let _e4383 = (_e4353 * 0.618034f);
                                                                                                                            let _e4390 = function_4((_e4376 + (2.7f * (_e4383 - floor(_e4383)))), _e4381, (_e4354 * _e4374), _e4349, _e2530);
                                                                                                                            phi_9802_ = ((1f - _e4370) * _e4390);
                                                                                                                        } else {
                                                                                                                            phi_9802_ = 0f;
                                                                                                                        }
                                                                                                                        let _e4393 = phi_9802_;
                                                                                                                        if (_e4370 > 0f) {
                                                                                                                            let _e4396 = ((_e4353 + 1f) * 0.618034f);
                                                                                                                            let _e4403 = function_4((_e4376 + (2.7f * (_e4396 - floor(_e4396)))), _e4381, ((_e4354 - 1f) * _e4374), _e4349, _e2530);
                                                                                                                            phi_9820_ = (_e4393 + (_e4370 * _e4403));
                                                                                                                        } else {
                                                                                                                            phi_9820_ = _e4393;
                                                                                                                        }
                                                                                                                        let _e4407 = phi_9820_;
                                                                                                                        let _e4413 = (_e4407 / sqrt((1f - ((2f * _e4370) * (1f - _e4370)))));
                                                                                                                        let _e4416 = (_e4292 / (5.5f + (1.16f * _e2857)));
                                                                                                                        let _e4417 = (_e4416 * _e4416);
                                                                                                                        let _e4418 = (_e4417 * _e4417);
                                                                                                                        let _e4425 = (5f * (1f - (_e4292 / _e2862)));
                                                                                                                        if (_e4425 != _e4425) {
                                                                                                                            phi_20840_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20840_ = (0f >= _e4425);
                                                                                                                        }
                                                                                                                        let _e4429 = phi_20840_;
                                                                                                                        let _e4430 = select(_e4425, 0f, _e4429);
                                                                                                                        if (_e4430 != _e4430) {
                                                                                                                            phi_20855_ = true;
                                                                                                                        } else {
                                                                                                                            phi_20855_ = (1f <= _e4430);
                                                                                                                        }
                                                                                                                        let _e4434 = phi_20855_;
                                                                                                                        let _e4435 = select(_e4430, 1f, _e4434);
                                                                                                                        let _e4448 = exp2((2.85f * _e4413));
                                                                                                                        let _e4454 = function_2((((_e4291 * _e3855.z) * sqrt(sqrt(((((17.651384f * _e4313) * _e4313) * _e4313) * select(_e4318, 0f, _e4322))))) * (1.02f + (0.09f * _e4413))));
                                                                                                                        let _e4455 = ((0.36f + ((1.51f * _e4448) / (1f + (0.095f * _e4448)))) * ((0.035f + (0.965f / (1f + (_e4418 * _e4418)))) * ((_e4435 * _e4435) * (3f - (2f * _e4435)))));
                                                                                                                        let _e4463 = (1.15f * sqrt(_e3855.w));
                                                                                                                        let _e4468 = ((1f - _e4258) * (1f - exp2((-1.442695f * (((_e4018 * _e3984) * (0.65f + (0.25f * _e4146))) / select(_e4302, 1f, (_e4302 > 1f)))))));
                                                                                                                        phi_9886_ = vec4<f32>((_e4253 + (((_e4454.x * _e4455) * _e4463) * _e4468)), (_e4255 + (((_e4454.y * _e4455) * _e4463) * _e4468)), (_e4257 + (((_e4454.z * _e4455) * _e4463) * _e4468)), (_e4258 + _e4468));
                                                                                                                    } else {
                                                                                                                        phi_9886_ = _e4259;
                                                                                                                    }
                                                                                                                    let _e4478 = phi_9886_;
                                                                                                                    phi_9887_ = _e4478;
                                                                                                                } else {
                                                                                                                    phi_9887_ = _e4259;
                                                                                                                }
                                                                                                                let _e4480 = phi_9887_;
                                                                                                                let _e4488 = ((1f - _e4480.w) * (1f - exp2(((-1.442695f * (1f - _e4240)) * _e4148))));
                                                                                                                phi_9913_ = vec4<f32>((_e4480.x + (_e4197 * _e4488)), (_e4480.y + (_e4199 * _e4488)), (_e4480.z + (_e4201 * _e4488)), (_e4480.w + _e4488));
                                                                                                            } else {
                                                                                                                phi_9913_ = _e4232;
                                                                                                            }
                                                                                                            let _e4501 = phi_9913_;
                                                                                                            phi_9914_ = _e4501;
                                                                                                        }
                                                                                                        let _e4503 = phi_9914_;
                                                                                                        phi_9915_ = _e4503;
                                                                                                        phi_9916_ = _e4027;
                                                                                                    }
                                                                                                    let _e4505 = phi_9915_;
                                                                                                    let _e4507 = phi_9916_;
                                                                                                    phi_9917_ = _e4505;
                                                                                                    phi_9918_ = _e3953;
                                                                                                    phi_9919_ = _e4507;
                                                                                                }
                                                                                                let _e4509 = phi_9917_;
                                                                                                let _e4511 = phi_9918_;
                                                                                                let _e4513 = phi_9919_;
                                                                                                phi_9927_ = _e4509;
                                                                                                phi_9928_ = select(_e4513, true, _e4511);
                                                                                            }
                                                                                            let _e4516 = phi_9927_;
                                                                                            let _e4518 = phi_9928_;
                                                                                            phi_9932_ = _e4516;
                                                                                            phi_9933_ = _e4518;
                                                                                        }
                                                                                        let _e4520 = phi_9932_;
                                                                                        let _e4522 = phi_9933_;
                                                                                        phi_9934_ = _e4520;
                                                                                        phi_9935_ = _e3874;
                                                                                        phi_9936_ = _e4522;
                                                                                    }
                                                                                    let _e4524 = phi_9934_;
                                                                                    let _e4526 = phi_9935_;
                                                                                    let _e4528 = phi_9936_;
                                                                                    phi_9944_ = _e4524;
                                                                                    phi_9945_ = select(_e4528, true, _e4526);
                                                                                }
                                                                                let _e4531 = phi_9944_;
                                                                                let _e4533 = phi_9945_;
                                                                                phi_9949_ = _e4531;
                                                                                phi_9950_ = _e4533;
                                                                            }
                                                                            let _e4535 = phi_9949_;
                                                                            let _e4537 = phi_9950_;
                                                                            phi_9951_ = _e4535;
                                                                            phi_9952_ = _e3553;
                                                                            phi_9953_ = _e4537;
                                                                        }
                                                                        let _e4539 = phi_9951_;
                                                                        let _e4541 = phi_9952_;
                                                                        let _e4543 = phi_9953_;
                                                                        phi_9954_ = _e4539;
                                                                        phi_9955_ = _e4541;
                                                                        phi_9956_ = _e4543;
                                                                    }
                                                                    let _e4545 = phi_9954_;
                                                                    let _e4547 = phi_9955_;
                                                                    let _e4549 = phi_9956_;
                                                                    phi_9957_ = _e4545;
                                                                    phi_9958_ = _e4547;
                                                                    phi_9959_ = _e4549;
                                                                }
                                                                let _e4551 = phi_9957_;
                                                                let _e4553 = phi_9958_;
                                                                let _e4555 = phi_9959_;
                                                                phi_9960_ = _e4551;
                                                                phi_9961_ = _e4553;
                                                                phi_9962_ = _e4555;
                                                            }
                                                            let _e4557 = phi_9960_;
                                                            let _e4559 = phi_9961_;
                                                            let _e4561 = phi_9962_;
                                                            phi_9963_ = _e4557;
                                                            phi_9964_ = _e4559;
                                                            phi_9965_ = _e4561;
                                                        }
                                                        let _e4563 = phi_9963_;
                                                        let _e4565 = phi_9964_;
                                                        let _e4567 = phi_9965_;
                                                        phi_9974_ = select(_e4563, _e3301, vec4(select(_e4567, true, _e4565)));
                                                    } else {
                                                        phi_9974_ = _e3301;
                                                    }
                                                    let _e4572 = phi_9974_;
                                                    if _e3309 {
                                                        phi_9984_ = _e2882;
                                                    } else {
                                                        phi_9984_ = vec2<f32>((_e2882.x + _e3504), (_e2882.y + _e3505));
                                                    }
                                                    let _e4579 = phi_9984_;
                                                    phi_9985_ = _e4579;
                                                    phi_9986_ = _e4572;
                                                } else {
                                                    phi_9985_ = _e2882;
                                                    phi_9986_ = _e3301;
                                                }
                                                let _e4581 = phi_9985_;
                                                let _e4583 = phi_9986_;
                                                if _e3306 {
                                                    phi_10011_ = vec4<f32>();
                                                    phi_10012_ = u32();
                                                    phi_10013_ = false;
                                                    phi_10014_ = false;
                                                } else {
                                                    let _e4584 = (_e3063 <= 0f);
                                                    if _e4584 {
                                                        phi_10008_ = vec4<f32>();
                                                        phi_10009_ = u32();
                                                    } else {
                                                        phi_10008_ = vec4<f32>((_e2884.x + _e3055), (_e2884.y + _e3056), (_e2884.z + _e3057), (_e2884.w + _e3058));
                                                        phi_10009_ = (_e2886 + 1u);
                                                    }
                                                    let _e4592 = phi_10008_;
                                                    let _e4594 = phi_10009_;
                                                    phi_10011_ = _e4592;
                                                    phi_10012_ = _e4594;
                                                    phi_10013_ = !(_e4584);
                                                    phi_10014_ = _e4584;
                                                }
                                                let _e4597 = phi_10011_;
                                                let _e4599 = phi_10012_;
                                                let _e4601 = phi_10013_;
                                                let _e4603 = phi_10014_;
                                                phi_10015_ = _e4583;
                                                phi_10016_ = _e4581;
                                                phi_10019_ = _e4597;
                                                phi_10020_ = _e4599;
                                                phi_10022_ = _e4601;
                                                phi_10023_ = _e3306;
                                                phi_10024_ = _e4603;
                                            } else {
                                                phi_10015_ = vec4<f32>();
                                                phi_10016_ = vec2<f32>();
                                                phi_10019_ = vec4<f32>();
                                                phi_10020_ = u32();
                                                phi_10022_ = false;
                                                phi_10023_ = false;
                                                phi_10024_ = false;
                                            }
                                            let _e4605 = phi_10015_;
                                            let _e4607 = phi_10016_;
                                            let _e4609 = phi_10019_;
                                            let _e4611 = phi_10020_;
                                            let _e4613 = phi_10022_;
                                            let _e4615 = phi_10023_;
                                            let _e4617 = phi_10024_;
                                            phi_10026_ = _e4605;
                                            phi_10027_ = _e2966;
                                            phi_10028_ = _e2968;
                                            phi_10029_ = _e2970;
                                            phi_10030_ = _e2972;
                                            phi_10031_ = _e2974;
                                            phi_10032_ = _e3063;
                                            phi_10033_ = _e3075;
                                            phi_10034_ = _e3076;
                                            phi_10035_ = _e3077;
                                            phi_10036_ = _e3078;
                                            phi_10037_ = _e3083;
                                            phi_10038_ = _e3084;
                                            phi_10039_ = _e3085;
                                            phi_10040_ = _e3086;
                                            phi_10041_ = _e4607;
                                            phi_10044_ = _e4609;
                                            phi_10045_ = _e4611;
                                            phi_10047_ = _e3066;
                                            phi_10048_ = _e3303;
                                            phi_10049_ = _e4613;
                                            phi_10050_ = _e4615;
                                            phi_10051_ = _e4617;
                                            phi_10052_ = !(_e3305);
                                        } else {
                                            phi_10026_ = vec4<f32>();
                                            phi_10027_ = f32();
                                            phi_10028_ = f32();
                                            phi_10029_ = f32();
                                            phi_10030_ = f32();
                                            phi_10031_ = f32();
                                            phi_10032_ = f32();
                                            phi_10033_ = f32();
                                            phi_10034_ = f32();
                                            phi_10035_ = f32();
                                            phi_10036_ = f32();
                                            phi_10037_ = f32();
                                            phi_10038_ = f32();
                                            phi_10039_ = f32();
                                            phi_10040_ = f32();
                                            phi_10041_ = vec2<f32>();
                                            phi_10044_ = vec4<f32>();
                                            phi_10045_ = u32();
                                            phi_10047_ = vec4<f32>();
                                            phi_10048_ = vec4<f32>();
                                            phi_10049_ = false;
                                            phi_10050_ = false;
                                            phi_10051_ = false;
                                            phi_10052_ = false;
                                        }
                                        let _e4620 = phi_10026_;
                                        let _e4622 = phi_10027_;
                                        let _e4624 = phi_10028_;
                                        let _e4626 = phi_10029_;
                                        let _e4628 = phi_10030_;
                                        let _e4630 = phi_10031_;
                                        let _e4632 = phi_10032_;
                                        let _e4634 = phi_10033_;
                                        let _e4636 = phi_10034_;
                                        let _e4638 = phi_10035_;
                                        let _e4640 = phi_10036_;
                                        let _e4642 = phi_10037_;
                                        let _e4644 = phi_10038_;
                                        let _e4646 = phi_10039_;
                                        let _e4648 = phi_10040_;
                                        let _e4650 = phi_10041_;
                                        let _e4652 = phi_10044_;
                                        let _e4654 = phi_10045_;
                                        let _e4656 = phi_10047_;
                                        let _e4658 = phi_10048_;
                                        let _e4660 = phi_10049_;
                                        let _e4662 = phi_10050_;
                                        let _e4664 = phi_10051_;
                                        let _e4666 = phi_10052_;
                                        phi_10054_ = _e4620;
                                        phi_10055_ = _e4622;
                                        phi_10056_ = _e4624;
                                        phi_10057_ = _e4626;
                                        phi_10058_ = _e4628;
                                        phi_10059_ = _e4630;
                                        phi_10060_ = _e4632;
                                        phi_10061_ = _e4634;
                                        phi_10062_ = _e4636;
                                        phi_10063_ = _e4638;
                                        phi_10064_ = _e4640;
                                        phi_10065_ = _e4642;
                                        phi_10066_ = _e4644;
                                        phi_10067_ = _e4646;
                                        phi_10068_ = _e4648;
                                        phi_10069_ = _e4650;
                                        phi_8025_ = _e4652;
                                        phi_8027_ = _e4654;
                                        phi_8031_ = _e4656;
                                        phi_10071_ = _e4658;
                                        phi_10072_ = _e4660;
                                        phi_10073_ = _e4662;
                                        phi_10074_ = _e4664;
                                        phi_10076_ = _e4666;
                                        phi_10077_ = !(_e2920);
                                    } else {
                                        phi_10054_ = vec4<f32>();
                                        phi_10055_ = f32();
                                        phi_10056_ = f32();
                                        phi_10057_ = f32();
                                        phi_10058_ = f32();
                                        phi_10059_ = f32();
                                        phi_10060_ = f32();
                                        phi_10061_ = f32();
                                        phi_10062_ = f32();
                                        phi_10063_ = f32();
                                        phi_10064_ = f32();
                                        phi_10065_ = f32();
                                        phi_10066_ = f32();
                                        phi_10067_ = f32();
                                        phi_10068_ = f32();
                                        phi_10069_ = vec2<f32>();
                                        phi_8025_ = vec4<f32>();
                                        phi_8027_ = u32();
                                        phi_8031_ = vec4<f32>();
                                        phi_10071_ = vec4<f32>();
                                        phi_10072_ = false;
                                        phi_10073_ = false;
                                        phi_10074_ = false;
                                        phi_10076_ = false;
                                        phi_10077_ = false;
                                    }
                                    let _e4669 = phi_10054_;
                                    let _e4671 = phi_10055_;
                                    let _e4673 = phi_10056_;
                                    let _e4675 = phi_10057_;
                                    let _e4677 = phi_10058_;
                                    let _e4679 = phi_10059_;
                                    let _e4681 = phi_10060_;
                                    let _e4683 = phi_10061_;
                                    let _e4685 = phi_10062_;
                                    let _e4687 = phi_10063_;
                                    let _e4689 = phi_10064_;
                                    let _e4691 = phi_10065_;
                                    let _e4693 = phi_10066_;
                                    let _e4695 = phi_10067_;
                                    let _e4697 = phi_10068_;
                                    let _e4699 = phi_10069_;
                                    let _e4701 = phi_8025_;
                                    let _e4703 = phi_8027_;
                                    let _e4705 = phi_8031_;
                                    let _e4707 = phi_10071_;
                                    let _e4709 = phi_10072_;
                                    let _e4711 = phi_10073_;
                                    let _e4713 = phi_10074_;
                                    let _e4715 = phi_10076_;
                                    let _e4717 = phi_10077_;
                                    continue;
                                    continuing {
                                        phi_8021_ = _e4699;
                                        phi_8024_ = _e4701;
                                        phi_8026_ = _e4703;
                                        phi_8028_ = _e4669;
                                        phi_8030_ = _e4705;
                                        phi_26004_ = _e2657;
                                        phi_12394_ = _e4717;
                                        phi_12393_ = _e4715;
                                        phi_12392_ = !(_e2891);
                                        phi_12391_ = _e4713;
                                        phi_12390_ = _e4711;
                                        phi_12389_ = _e4707;
                                        phi_12388_ = _e4669;
                                        phi_12387_ = _e4699;
                                        phi_12386_ = _e4697;
                                        phi_12385_ = _e4695;
                                        phi_12384_ = _e4693;
                                        phi_12383_ = _e4691;
                                        phi_12382_ = _e4689;
                                        phi_12381_ = _e4687;
                                        phi_12380_ = _e4685;
                                        phi_12379_ = _e4683;
                                        phi_12378_ = _e4681;
                                        phi_12377_ = _e4679;
                                        phi_12376_ = _e4677;
                                        phi_12375_ = _e4675;
                                        phi_12374_ = _e4673;
                                        phi_12373_ = _e4671;
                                        break if !(_e4709);
                                    }
                                }
                                let _e4721 = phi_26004_;
                                let _e4723 = phi_12394_;
                                let _e4725 = phi_12393_;
                                let _e4727 = phi_12392_;
                                let _e4729 = phi_12391_;
                                let _e4731 = phi_12390_;
                                let _e4733 = phi_12389_;
                                let _e4735 = phi_12388_;
                                let _e4737 = phi_12387_;
                                let _e4739 = phi_12386_;
                                let _e4741 = phi_12385_;
                                let _e4743 = phi_12384_;
                                let _e4745 = phi_12383_;
                                let _e4747 = phi_12382_;
                                let _e4749 = phi_12381_;
                                let _e4751 = phi_12380_;
                                let _e4753 = phi_12379_;
                                let _e4755 = phi_12378_;
                                let _e4757 = phi_12377_;
                                let _e4759 = phi_12376_;
                                let _e4761 = phi_12375_;
                                let _e4763 = phi_12374_;
                                let _e4765 = phi_12373_;
                                phi_26360_ = _e4721;
                                if _e4721 {
                                    break;
                                }
                                if _e4731 {
                                    phi_10082_ = type_16(_e4735, vec4<f32>(0f, 0f, 0f, -1f));
                                } else {
                                    phi_10082_ = type_16();
                                }
                                let _e4768 = phi_10082_;
                                let _e4769 = select(_e4729, false, _e4731);
                                if _e4769 {
                                    let _e4774 = local_54;
                                    let _e4777 = (_e4774.x / (_e4774.x - _e4755));
                                    let _e4791 = (_e4777 - ((_e4774.x + (_e4777 * (_e4763 + (_e4777 * (_e4753 + (_e4777 * _e4745)))))) / (_e4763 + (_e4777 * ((2f * _e4753) + ((3f * _e4777) * _e4745))))));
                                    let _e4793 = select(_e4791, 0f, (_e4791 < 0f));
                                    let _e4795 = select(_e4793, 1f, (_e4793 > 1f));
                                    let _e4812 = local_55;
                                    let _e4814 = (_e4812.y + ((_e4761 + ((_e4751 + (_e4743 * _e4795)) * _e4795)) * _e4795));
                                    let _e4816 = local_56;
                                    let _e4818 = (_e4816.z + ((_e4759 + ((_e4749 + (_e4741 * _e4795)) * _e4795)) * _e4795));
                                    let _e4820 = local_57;
                                    let _e4822 = (_e4820.w + ((_e4757 + ((_e4747 + (_e4739 * _e4795)) * _e4795)) * _e4795));
                                    let _e4826 = global_1.member.member_1[3u];
                                    let _e4829 = (0.11270166f * _e4795);
                                    let _e4835 = (_e4774.x + ((_e4763 + ((_e4753 + (_e4745 * _e4829)) * _e4829)) * _e4829));
                                    let _e4841 = (2f * _e2808);
                                    let _e4842 = (_e2680 * _e2797);
                                    let _e4847 = (0.5f * _e4795);
                                    let _e4853 = (_e4774.x + ((_e4763 + ((_e4753 + (_e4745 * _e4847)) * _e4847)) * _e4847));
                                    let _e4864 = (0.88729835f * _e4795);
                                    let _e4870 = (_e4774.x + ((_e4763 + ((_e4753 + (_e4745 * _e4864)) * _e4864)) * _e4864));
                                    let _e4888 = ((_e4826 - _e4737.x) - ((((_e2680 * (((_e4835 * (_e4841 - (_e4842 * _e4835))) / ((1f - (_e2702 * _e4835)) * (1f - (_e2703 * _e4835)))) + ((_e4870 * (_e4841 - (_e4842 * _e4870))) / ((1f - (_e2702 * _e4870)) * (1f - (_e2703 * _e4870)))))) * 5f) + ((_e2680 * ((_e4853 * (_e4841 - (_e4842 * _e4853))) / ((1f - (_e2702 * _e4853)) * (1f - (_e2703 * _e4853))))) * 8f)) * ((_e4765 * _e4795) * 0.055555556f)));
                                    let _e4889 = cos(_e4888);
                                    let _e4890 = sin(_e4888);
                                    let _e4897 = (1f / sqrt((((_e4814 * _e4814) + (_e4818 * _e4818)) + (_e4822 * _e4822))));
                                    phi_10237_ = type_16(_e4735, vec4<f32>((((_e4889 * _e4814) - (_e4890 * _e4818)) * _e4897), (((_e4890 * _e4814) + (_e4889 * _e4818)) * _e4897), (_e4822 * _e4897), 0f));
                                } else {
                                    phi_10237_ = _e4768;
                                }
                                let _e4910 = phi_10237_;
                                let _e4911 = select(_e4731, true, _e4769);
                                let _e4915 = select(select(select(_e4727, false, _e4731), false, _e4769), false, _e4911);
                                if _e4915 {
                                    let _e4919 = local_58;
                                    phi_10253_ = type_16(_e4919, vec4<f32>(0f, 0f, 0f, -2f));
                                } else {
                                    phi_10253_ = type_16();
                                }
                                let _e4922 = phi_10253_;
                                let _e4923 = select(select(select(select(_e4725, false, _e4731), false, _e4769), false, _e4911), false, _e4915);
                                if _e4923 {
                                    let _e4927 = local_59;
                                    phi_10261_ = type_16(_e4927, _e4733);
                                } else {
                                    phi_10261_ = _e4910;
                                }
                                let _e4930 = phi_10261_;
                                let _e4931 = select(select(_e4911, false, _e4915), true, _e4923);
                                let _e4933 = select(select(select(select(select(select(_e4723, false, _e4731), false, _e4769), false, _e4911), false, _e4915), false, _e4923), false, _e4931);
                                if _e4933 {
                                    let _e4935 = local_60;
                                    phi_10272_ = type_16(_e4935, vec4<f32>(0f, 0f, 0f, -1f));
                                } else {
                                    phi_10272_ = _e4930;
                                }
                                let _e4938 = phi_10272_;
                                if select(_e4931, true, _e4933) {
                                    phi_10277_ = _e4938;
                                } else {
                                    phi_10277_ = _e4922;
                                }
                                let _e4941 = phi_10277_;
                                let _e4945 = (_e4941.member_1.w == 0f);
                                if _e4945 {
                                    if _e656 {
                                        phi_10341_ = (1f - _e4941.member.w);
                                    } else {
                                        if (_e4941.member.x <= 0f) {
                                            phi_10335_ = f32();
                                            phi_10336_ = true;
                                        } else {
                                            if (_e655 < 0.5f) {
                                                phi_10333_ = f32();
                                                phi_10334_ = true;
                                            } else {
                                                let _e4949 = (_e655 > 1.5f);
                                                if _e4949 {
                                                    phi_10332_ = f32();
                                                } else {
                                                    if (_e2525 > 0.5f) {
                                                        phi_10331_ = 0f;
                                                    } else {
                                                        let _e4951 = (15f + _e2857);
                                                        if (_e4951 != _e4951) {
                                                            phi_20876_ = true;
                                                        } else {
                                                            phi_20876_ = (18f >= _e4951);
                                                        }
                                                        let _e4955 = phi_20876_;
                                                        let _e4956 = select(_e4951, 18f, _e4955);
                                                        let _e4959 = ((_e4941.member.x - _e4956) / (42f - _e4956));
                                                        if (_e4959 != _e4959) {
                                                            phi_20895_ = true;
                                                        } else {
                                                            phi_20895_ = (0f >= _e4959);
                                                        }
                                                        let _e4963 = phi_20895_;
                                                        let _e4964 = select(_e4959, 0f, _e4963);
                                                        if (_e4964 != _e4964) {
                                                            phi_20910_ = true;
                                                        } else {
                                                            phi_20910_ = (1f <= _e4964);
                                                        }
                                                        let _e4968 = phi_20910_;
                                                        let _e4969 = select(_e4964, 1f, _e4968);
                                                        phi_10331_ = ((_e4969 * _e4969) * (3f - (2f * _e4969)));
                                                    }
                                                    let _e4975 = phi_10331_;
                                                    phi_10332_ = _e4975;
                                                }
                                                let _e4977 = phi_10332_;
                                                phi_10333_ = _e4977;
                                                phi_10334_ = _e4949;
                                            }
                                            let _e4979 = phi_10333_;
                                            let _e4981 = phi_10334_;
                                            phi_10335_ = _e4979;
                                            phi_10336_ = _e4981;
                                        }
                                        let _e4983 = phi_10335_;
                                        let _e4985 = phi_10336_;
                                        phi_10341_ = select(_e4983, 1f, _e4985);
                                    }
                                    let _e4990 = phi_10341_;
                                    let _e4991 = (_e4990 > 0f);
                                    if _e4991 {
                                        if (_e4941.member_1.x == 0f) {
                                            phi_10358_ = (_e4941.member_1.y != 0f);
                                        } else {
                                            phi_10358_ = true;
                                        }
                                        let _e4999 = phi_10358_;
                                        if _e4999 {
                                            phi_10364_ = (atan2(_e4941.member_1.y, _e4941.member_1.x) * 0.15915494f);
                                        } else {
                                            phi_10364_ = 0f;
                                        }
                                        let _e5003 = phi_10364_;
                                        if (_e5003 < 0f) {
                                            phi_10370_ = (_e5003 + 1f);
                                        } else {
                                            phi_10370_ = _e5003;
                                        }
                                        let _e5007 = phi_10370_;
                                        let _e5009 = select(_e4941.member_1.z, -1f, (_e4941.member_1.z < -1f));
                                        let _e5015 = ((_e5007 * 2048f) - 0.5f);
                                        let _e5016 = ((acos(select(_e5009, 1f, (_e5009 > 1f))) * 325.9493f) - 0.5f);
                                        let _e5017 = floor(_e5015);
                                        let _e5018 = floor(_e5016);
                                        let _e5025 = select(0i, select(select(i32(_e5017), i32(-2147483648), (_e5017 < -2147483600f)), 2147483647i, (_e5017 > 2147483500f)), (_e5017 == _e5017));
                                        let _e5032 = select(0i, select(select(i32(_e5018), i32(-2147483648), (_e5018 < -2147483600f)), 2147483647i, (_e5018 > 2147483500f)), (_e5018 == _e5018));
                                        let _e5034 = select(_e5025, 2047i, (_e5025 < 0i));
                                        let _e5036 = select(0i, _e5032, (0i < _e5032));
                                        if (_e5025 == 2047i) {
                                            phi_10432_ = 0i;
                                        } else {
                                            phi_10432_ = (_e5025 + 1i);
                                        }
                                        let _e5040 = phi_10432_;
                                        let _e5041 = (_e5032 + 1i);
                                        let _e5043 = select(_e5041, 1023i, (1023i < _e5041));
                                        let _e5044 = (_e5015 - _e5017);
                                        let _e5045 = (_e5016 - _e5018);
                                        let _e5047 = textureLoad(global_4, vec2<i32>(_e5034, _e5036), 0u);
                                        let _e5049 = textureLoad(global_4, vec2<i32>(_e5040, _e5036), 0u);
                                        let _e5051 = textureLoad(global_4, vec2<i32>(_e5034, _e5043), 0u);
                                        let _e5053 = textureLoad(global_4, vec2<i32>(_e5040, _e5043), 0u);
                                        let _e5060 = exp2(((_e5047.w * 255f) - 32f));
                                        let _e5070 = exp2(((_e5049.w * 255f) - 32f));
                                        let _e5074 = (1f - _e5044);
                                        let _e5090 = exp2(((_e5051.w * 255f) - 32f));
                                        let _e5100 = exp2(((_e5053.w * 255f) - 32f));
                                        let _e5113 = (1f - _e5045);
                                        phi_10540_ = vec3<f32>((((((_e5047.x * _e5060) * _e5074) + ((_e5049.x * _e5070) * _e5044)) * _e5113) + ((((_e5051.x * _e5090) * _e5074) + ((_e5053.x * _e5100) * _e5044)) * _e5045)), (((((_e5047.y * _e5060) * _e5074) + ((_e5049.y * _e5070) * _e5044)) * _e5113) + ((((_e5051.y * _e5090) * _e5074) + ((_e5053.y * _e5100) * _e5044)) * _e5045)), (((((_e5047.z * _e5060) * _e5074) + ((_e5049.z * _e5070) * _e5044)) * _e5113) + ((((_e5051.z * _e5090) * _e5074) + ((_e5053.z * _e5100) * _e5044)) * _e5045)));
                                    } else {
                                        phi_10540_ = vec3<f32>();
                                    }
                                    let _e5125 = phi_10540_;
                                    phi_10542_ = _e5125;
                                    phi_10543_ = !(_e4991);
                                } else {
                                    phi_10542_ = vec3<f32>();
                                    phi_10543_ = true;
                                }
                                let _e5128 = phi_10542_;
                                let _e5130 = phi_10543_;
                                let _e5132 = select(_e5128, vec3<f32>(0f, 0f, 0f), vec3(_e5130));
                                let _e5139 = (_e643 / sqrt((1f + (_e644 * ((_e2675 * _e2675) + (_e2676 * _e2676))))));
                                if _e656 {
                                    phi_10978_ = vec3<f32>(_e4941.member.x, _e4941.member.y, _e4941.member.z);
                                } else {
                                    if _e2870 {
                                        if (_e4941.member.x > 0f) {
                                            if (_e2525 > 0.5f) {
                                                if (_e4941.member.x <= _e2857) {
                                                    phi_20966_ = 0f;
                                                } else {
                                                    let _e5302 = sqrt(_e2857);
                                                    let _e5303 = (_e2857 - 1f);
                                                    let _e5307 = ((_e5303 / (_e5302 + 1f)) + (1f - _e2680));
                                                    let _e5310 = (((3f * _e5307) * _e5307) / _e5302);
                                                    let _e5311 = (3f * _e5303);
                                                    let _e5315 = ((_e4941.member.x - _e2857) / (sqrt(_e4941.member.x) + _e5302));
                                                    let _e5319 = (_e5315 * 0.092648365f);
                                                    let _e5320 = (4f * _e5310);
                                                    let _e5321 = (_e5303 * 6f);
                                                    let _e5322 = (4f * _e5302);
                                                    let _e5330 = (3f * _e5302);
                                                    let _e5338 = (_e5315 * 0.16412218f);
                                                    let _e5355 = (_e5315 * 0.046344984f);
                                                    let _e5370 = (_e5315 * 0.2631304f);
                                                    let _e5388 = (_e5315 * 0.01990066f);
                                                    let _e5403 = (_e5315 * 0.38743395f);
                                                    let _e5421 = (_e5315 * 0.0069746496f);
                                                    let _e5436 = (_e5315 * 0.52935356f);
                                                    let _e5454 = (_e5315 * 0.0018291775f);
                                                    let _e5469 = (_e5315 * 0.67614776f);
                                                    let _e5487 = (_e5315 * 0.00030325298f);
                                                    let _e5502 = (_e5315 * 0.8116848f);
                                                    let _e5520 = (_e5315 * 0.000021282705f);
                                                    let _e5535 = (_e5315 * 0.9191453f);
                                                    let _e5553 = (_e5315 * 0.0000001488381f);
                                                    let _e5568 = (_e5315 * 0.9841854f);
                                                    phi_20966_ = (((((17.651384f * _e2857) * _e2857) * _e2857) * (((1.5f * _e5315) * _e5315) * ((((((((0.1894506f * (((0.018969808f * (_e5320 + (_e5319 * (_e5321 + (_e5319 * (_e5322 + _e5319)))))) / ((_e5302 + _e5319) * (_e5310 + (_e5319 * (_e5311 + (_e5319 * (_e5330 + _e5319))))))) + ((0.049197774f * (_e5320 + (_e5338 * (_e5321 + (_e5338 * (_e5322 + _e5338)))))) / ((_e5302 + _e5338) * (_e5310 + (_e5338 * (_e5311 + (_e5338 * (_e5330 + _e5338))))))))) + (0.1826034f * (((0.005979588f * (_e5320 + (_e5355 * (_e5321 + (_e5355 * (_e5322 + _e5355)))))) / ((_e5302 + _e5355) * (_e5310 + (_e5355 * (_e5311 + (_e5355 * (_e5330 + _e5355))))))) + ((0.10804841f * (_e5320 + (_e5370 * (_e5321 + (_e5370 * (_e5322 + _e5370)))))) / ((_e5302 + _e5370) * (_e5310 + (_e5370 * (_e5311 + (_e5370 * (_e5330 + _e5370)))))))))) + (0.1691565f * (((0.0014614337f * (_e5320 + (_e5388 * (_e5321 + (_e5388 * (_e5322 + _e5388)))))) / ((_e5302 + _e5388) * (_e5310 + (_e5388 * (_e5311 + (_e5388 * (_e5330 + _e5388))))))) + ((0.20590305f * (_e5320 + (_e5403 * (_e5321 + (_e5403 * (_e5322 + _e5403)))))) / ((_e5302 + _e5403) * (_e5310 + (_e5403 * (_e5311 + (_e5403 * (_e5330 + _e5403)))))))))) + (0.149596f * (((0.00025460718f * (_e5320 + (_e5421 * (_e5321 + (_e5421 * (_e5322 + _e5421)))))) / ((_e5302 + _e5421) * (_e5310 + (_e5421 * (_e5311 + (_e5421 * (_e5330 + _e5421))))))) + ((0.3463988f * (_e5320 + (_e5436 * (_e5321 + (_e5436 * (_e5322 + _e5436)))))) / ((_e5302 + _e5436) * (_e5310 + (_e5436 * (_e5311 + (_e5436 * (_e5330 + _e5436)))))))))) + (0.124629f * (((0.00002735855f * (_e5320 + (_e5454 * (_e5321 + (_e5454 * (_e5322 + _e5454)))))) / ((_e5302 + _e5454) * (_e5310 + (_e5454 * (_e5311 + (_e5454 * (_e5330 + _e5454))))))) + ((0.520878f * (_e5320 + (_e5469 * (_e5321 + (_e5469 * (_e5322 + _e5469)))))) / ((_e5302 + _e5469) * (_e5310 + (_e5469 * (_e5311 + (_e5469 * (_e5330 + _e5469)))))))))) + (0.09515851f * (((0.0000013688057f * (_e5320 + (_e5487 * (_e5321 + (_e5487 * (_e5322 + _e5487)))))) / ((_e5302 + _e5487) * (_e5310 + (_e5487 * (_e5311 + (_e5487 * (_e5330 + _e5487))))))) + ((0.70628345f * (_e5320 + (_e5502 * (_e5321 + (_e5502 * (_e5322 + _e5502)))))) / ((_e5302 + _e5502) * (_e5310 + (_e5502 * (_e5311 + (_e5502 * (_e5330 + _e5502)))))))))) + (0.06225352f * (((0.000000016344742f * (_e5320 + (_e5520 * (_e5321 + (_e5520 * (_e5322 + _e5520)))))) / ((_e5302 + _e5520) * (_e5310 + (_e5520 * (_e5311 + (_e5520 * (_e5330 + _e5520))))))) + ((0.86890763f * (_e5320 + (_e5535 * (_e5321 + (_e5535 * (_e5322 + _e5535)))))) / ((_e5302 + _e5535) * (_e5310 + (_e5535 * (_e5311 + (_e5535 * (_e5330 + _e5535)))))))))) + (0.02715246f * (((0.000000000004180134f * (_e5320 + (_e5553 * (_e5321 + (_e5553 * (_e5322 + _e5553)))))) / ((_e5302 + _e5553) * (_e5310 + (_e5553 * (_e5311 + (_e5553 * (_e5330 + _e5553))))))) + ((0.9737815f * (_e5320 + (_e5568 * (_e5321 + (_e5568 * (_e5322 + _e5568)))))) / ((_e5302 + _e5568) * (_e5310 + (_e5568 * (_e5311 + (_e5568 * (_e5330 + _e5568)))))))))))) / ((_e4941.member.x * _e4941.member.x) * (_e5310 + (_e5315 * (_e5311 + (_e5315 * (_e5330 + _e5315)))))));
                                                }
                                                let _e5599 = phi_20966_;
                                                let _e5601 = (_e4941.member.z * _e4941.member.z);
                                                phi_10767_ = vec3(((_e5599 * _e5601) * _e5601));
                                            } else {
                                                let _e5143 = (_e2857 / _e4941.member.x);
                                                let _e5148 = (1f - sqrt(_e5143));
                                                if (_e5148 != _e5148) {
                                                    phi_21792_ = true;
                                                } else {
                                                    phi_21792_ = (0f >= _e5148);
                                                }
                                                let _e5152 = phi_21792_;
                                                let _e5160 = global_1.member.member_1[3u];
                                                let _e5163 = ((_e2684 * _e2689) * cos((_e4941.member.y - _e5160)));
                                                let _e5164 = (_e2684 * _e2690);
                                                let _e5168 = (_e2707 + (_e4941.member.x * (_e4941.member.x - (2f * _e5163))));
                                                if (_e5168 != _e5168) {
                                                    phi_21807_ = true;
                                                } else {
                                                    phi_21807_ = (0.0001f >= _e5168);
                                                }
                                                let _e5172 = phi_21807_;
                                                let _e5173 = select(_e5168, 0.0001f, _e5172);
                                                let _e5174 = (_e4941.member.x - _e5163);
                                                let _e5184 = ((_e5139 * sqrt((_e5173 * (1f + ((_e5174 * _e5174) / ((_e5164 * _e5164) + (0.095f * _e5173))))))) / _e4941.member.x);
                                                let _e5188 = (7.5f * ((_e2857 * sqrt(_e2857)) + _e2680));
                                                let _e5192 = global_1.member.member[3u];
                                                let _e5195 = ((_e5192 - _e4941.member.w) / _e5188);
                                                let _e5196 = floor(_e5195);
                                                let _e5197 = (_e5195 - _e5196);
                                                let _e5199 = ((2f * _e5197) - 0.5f);
                                                if (_e5199 != _e5199) {
                                                    phi_21826_ = true;
                                                } else {
                                                    phi_21826_ = (0f >= _e5199);
                                                }
                                                let _e5203 = phi_21826_;
                                                let _e5204 = select(_e5199, 0f, _e5203);
                                                if (_e5204 != _e5204) {
                                                    phi_21841_ = true;
                                                } else {
                                                    phi_21841_ = (1f <= _e5204);
                                                }
                                                let _e5208 = phi_21841_;
                                                let _e5209 = select(_e5204, 1f, _e5208);
                                                let _e5213 = ((_e5209 * _e5209) * (3f - (2f * _e5209)));
                                                let _e5217 = (_e5188 / ((_e4941.member.x * sqrt(_e4941.member.x)) + _e2680));
                                                let _e5219 = log((_e4941.member.x / _e2857));
                                                let _e5224 = ((_e4941.member.y - (6.2831855f * floor((_e4941.member.y * 0.15915494f)))) * 0.15915494f);
                                                if (_e5213 < 1f) {
                                                    let _e5226 = (_e5196 * 0.618034f);
                                                    let _e5233 = function_4((_e5219 + (2.7f * (_e5226 - floor(_e5226)))), _e5224, (_e5197 * _e5217), _e5184, _e2530);
                                                    phi_10704_ = ((1f - _e5213) * _e5233);
                                                } else {
                                                    phi_10704_ = 0f;
                                                }
                                                let _e5236 = phi_10704_;
                                                if (_e5213 > 0f) {
                                                    let _e5239 = ((_e5196 + 1f) * 0.618034f);
                                                    let _e5246 = function_4((_e5219 + (2.7f * (_e5239 - floor(_e5239)))), _e5224, ((_e5197 - 1f) * _e5217), _e5184, _e2530);
                                                    phi_10722_ = (_e5236 + (_e5213 * _e5246));
                                                } else {
                                                    phi_10722_ = _e5236;
                                                }
                                                let _e5250 = phi_10722_;
                                                let _e5256 = (_e5250 / sqrt((1f - ((2f * _e5213) * (1f - _e5213)))));
                                                let _e5259 = (_e4941.member.x / (5.5f + (1.16f * _e2857)));
                                                let _e5260 = (_e5259 * _e5259);
                                                let _e5261 = (_e5260 * _e5260);
                                                let _e5268 = (5f * (1f - (_e4941.member.x / _e2862)));
                                                if (_e5268 != _e5268) {
                                                    phi_21874_ = true;
                                                } else {
                                                    phi_21874_ = (0f >= _e5268);
                                                }
                                                let _e5272 = phi_21874_;
                                                let _e5273 = select(_e5268, 0f, _e5272);
                                                if (_e5273 != _e5273) {
                                                    phi_21889_ = true;
                                                } else {
                                                    phi_21889_ = (1f <= _e5273);
                                                }
                                                let _e5277 = phi_21889_;
                                                let _e5278 = select(_e5273, 1f, _e5277);
                                                let _e5292 = exp2((2.85f * _e5256));
                                                let _e5298 = function_2(((_e4941.member.z * sqrt(sqrt(((((17.651384f * _e5143) * _e5143) * _e5143) * select(_e5148, 0f, _e5152))))) * (1.02f + (0.09f * _e5256))));
                                                phi_10767_ = (_e5298 * ((0.36f + ((1.51f * _e5292) / (1f + (0.095f * _e5292)))) * ((0.035f + (0.965f / (1f + (_e5261 * _e5261)))) * ((_e5278 * _e5278) * (3f - (2f * _e5278))))));
                                            }
                                            let _e5606 = phi_10767_;
                                            phi_10768_ = _e5606;
                                        } else {
                                            phi_10768_ = vec3<f32>(0f, 0f, 0f);
                                        }
                                        let _e5608 = phi_10768_;
                                        phi_10769_ = _e5608;
                                    } else {
                                        phi_10769_ = vec3<f32>(0f, 0f, 0f);
                                    }
                                    let _e5610 = phi_10769_;
                                    if (_e4941.member_1.w > 0f) {
                                        if (_e655 > 1.5f) {
                                            if (_e2525 > 0.5f) {
                                                if (_e4941.member_1.x <= _e2857) {
                                                    phi_21937_ = 0f;
                                                } else {
                                                    let _e5773 = sqrt(_e2857);
                                                    let _e5774 = (_e2857 - 1f);
                                                    let _e5778 = ((_e5774 / (_e5773 + 1f)) + (1f - _e2680));
                                                    let _e5781 = (((3f * _e5778) * _e5778) / _e5773);
                                                    let _e5782 = (3f * _e5774);
                                                    let _e5786 = ((_e4941.member_1.x - _e2857) / (sqrt(_e4941.member_1.x) + _e5773));
                                                    let _e5790 = (_e5786 * 0.092648365f);
                                                    let _e5791 = (4f * _e5781);
                                                    let _e5792 = (_e5774 * 6f);
                                                    let _e5793 = (4f * _e5773);
                                                    let _e5801 = (3f * _e5773);
                                                    let _e5809 = (_e5786 * 0.16412218f);
                                                    let _e5826 = (_e5786 * 0.046344984f);
                                                    let _e5841 = (_e5786 * 0.2631304f);
                                                    let _e5859 = (_e5786 * 0.01990066f);
                                                    let _e5874 = (_e5786 * 0.38743395f);
                                                    let _e5892 = (_e5786 * 0.0069746496f);
                                                    let _e5907 = (_e5786 * 0.52935356f);
                                                    let _e5925 = (_e5786 * 0.0018291775f);
                                                    let _e5940 = (_e5786 * 0.67614776f);
                                                    let _e5958 = (_e5786 * 0.00030325298f);
                                                    let _e5973 = (_e5786 * 0.8116848f);
                                                    let _e5991 = (_e5786 * 0.000021282705f);
                                                    let _e6006 = (_e5786 * 0.9191453f);
                                                    let _e6024 = (_e5786 * 0.0000001488381f);
                                                    let _e6039 = (_e5786 * 0.9841854f);
                                                    phi_21937_ = (((((17.651384f * _e2857) * _e2857) * _e2857) * (((1.5f * _e5786) * _e5786) * ((((((((0.1894506f * (((0.018969808f * (_e5791 + (_e5790 * (_e5792 + (_e5790 * (_e5793 + _e5790)))))) / ((_e5773 + _e5790) * (_e5781 + (_e5790 * (_e5782 + (_e5790 * (_e5801 + _e5790))))))) + ((0.049197774f * (_e5791 + (_e5809 * (_e5792 + (_e5809 * (_e5793 + _e5809)))))) / ((_e5773 + _e5809) * (_e5781 + (_e5809 * (_e5782 + (_e5809 * (_e5801 + _e5809))))))))) + (0.1826034f * (((0.005979588f * (_e5791 + (_e5826 * (_e5792 + (_e5826 * (_e5793 + _e5826)))))) / ((_e5773 + _e5826) * (_e5781 + (_e5826 * (_e5782 + (_e5826 * (_e5801 + _e5826))))))) + ((0.10804841f * (_e5791 + (_e5841 * (_e5792 + (_e5841 * (_e5793 + _e5841)))))) / ((_e5773 + _e5841) * (_e5781 + (_e5841 * (_e5782 + (_e5841 * (_e5801 + _e5841)))))))))) + (0.1691565f * (((0.0014614337f * (_e5791 + (_e5859 * (_e5792 + (_e5859 * (_e5793 + _e5859)))))) / ((_e5773 + _e5859) * (_e5781 + (_e5859 * (_e5782 + (_e5859 * (_e5801 + _e5859))))))) + ((0.20590305f * (_e5791 + (_e5874 * (_e5792 + (_e5874 * (_e5793 + _e5874)))))) / ((_e5773 + _e5874) * (_e5781 + (_e5874 * (_e5782 + (_e5874 * (_e5801 + _e5874)))))))))) + (0.149596f * (((0.00025460718f * (_e5791 + (_e5892 * (_e5792 + (_e5892 * (_e5793 + _e5892)))))) / ((_e5773 + _e5892) * (_e5781 + (_e5892 * (_e5782 + (_e5892 * (_e5801 + _e5892))))))) + ((0.3463988f * (_e5791 + (_e5907 * (_e5792 + (_e5907 * (_e5793 + _e5907)))))) / ((_e5773 + _e5907) * (_e5781 + (_e5907 * (_e5782 + (_e5907 * (_e5801 + _e5907)))))))))) + (0.124629f * (((0.00002735855f * (_e5791 + (_e5925 * (_e5792 + (_e5925 * (_e5793 + _e5925)))))) / ((_e5773 + _e5925) * (_e5781 + (_e5925 * (_e5782 + (_e5925 * (_e5801 + _e5925))))))) + ((0.520878f * (_e5791 + (_e5940 * (_e5792 + (_e5940 * (_e5793 + _e5940)))))) / ((_e5773 + _e5940) * (_e5781 + (_e5940 * (_e5782 + (_e5940 * (_e5801 + _e5940)))))))))) + (0.09515851f * (((0.0000013688057f * (_e5791 + (_e5958 * (_e5792 + (_e5958 * (_e5793 + _e5958)))))) / ((_e5773 + _e5958) * (_e5781 + (_e5958 * (_e5782 + (_e5958 * (_e5801 + _e5958))))))) + ((0.70628345f * (_e5791 + (_e5973 * (_e5792 + (_e5973 * (_e5793 + _e5973)))))) / ((_e5773 + _e5973) * (_e5781 + (_e5973 * (_e5782 + (_e5973 * (_e5801 + _e5973)))))))))) + (0.06225352f * (((0.000000016344742f * (_e5791 + (_e5991 * (_e5792 + (_e5991 * (_e5793 + _e5991)))))) / ((_e5773 + _e5991) * (_e5781 + (_e5991 * (_e5782 + (_e5991 * (_e5801 + _e5991))))))) + ((0.86890763f * (_e5791 + (_e6006 * (_e5792 + (_e6006 * (_e5793 + _e6006)))))) / ((_e5773 + _e6006) * (_e5781 + (_e6006 * (_e5782 + (_e6006 * (_e5801 + _e6006)))))))))) + (0.02715246f * (((0.000000000004180134f * (_e5791 + (_e6024 * (_e5792 + (_e6024 * (_e5793 + _e6024)))))) / ((_e5773 + _e6024) * (_e5781 + (_e6024 * (_e5782 + (_e6024 * (_e5801 + _e6024))))))) + ((0.9737815f * (_e5791 + (_e6039 * (_e5792 + (_e6039 * (_e5793 + _e6039)))))) / ((_e5773 + _e6039) * (_e5781 + (_e6039 * (_e5782 + (_e6039 * (_e5801 + _e6039)))))))))))) / ((_e4941.member_1.x * _e4941.member_1.x) * (_e5781 + (_e5786 * (_e5782 + (_e5786 * (_e5801 + _e5786)))))));
                                                }
                                                let _e6070 = phi_21937_;
                                                let _e6072 = (_e4941.member_1.z * _e4941.member_1.z);
                                                phi_10964_ = vec3(((_e6070 * _e6072) * _e6072));
                                            } else {
                                                let _e5615 = (_e2857 / _e4941.member_1.x);
                                                let _e5620 = (1f - sqrt(_e5615));
                                                if (_e5620 != _e5620) {
                                                    phi_22763_ = true;
                                                } else {
                                                    phi_22763_ = (0f >= _e5620);
                                                }
                                                let _e5624 = phi_22763_;
                                                let _e5632 = global_1.member.member_1[3u];
                                                let _e5635 = ((_e2684 * _e2689) * cos((_e4941.member_1.y - _e5632)));
                                                let _e5636 = (_e2684 * _e2690);
                                                let _e5640 = (_e2707 + (_e4941.member_1.x * (_e4941.member_1.x - (2f * _e5635))));
                                                if (_e5640 != _e5640) {
                                                    phi_22778_ = true;
                                                } else {
                                                    phi_22778_ = (0.0001f >= _e5640);
                                                }
                                                let _e5644 = phi_22778_;
                                                let _e5645 = select(_e5640, 0.0001f, _e5644);
                                                let _e5646 = (_e4941.member_1.x - _e5635);
                                                let _e5656 = ((_e5139 * sqrt((_e5645 * (1f + ((_e5646 * _e5646) / ((_e5636 * _e5636) + (0.095f * _e5645))))))) / _e4941.member_1.x);
                                                let _e5660 = (7.5f * ((_e2857 * sqrt(_e2857)) + _e2680));
                                                let _e5664 = global_1.member.member[3u];
                                                let _e5666 = ((_e5664 - _e4941.member_1.w) / _e5660);
                                                let _e5667 = floor(_e5666);
                                                let _e5668 = (_e5666 - _e5667);
                                                let _e5670 = ((2f * _e5668) - 0.5f);
                                                if (_e5670 != _e5670) {
                                                    phi_22797_ = true;
                                                } else {
                                                    phi_22797_ = (0f >= _e5670);
                                                }
                                                let _e5674 = phi_22797_;
                                                let _e5675 = select(_e5670, 0f, _e5674);
                                                if (_e5675 != _e5675) {
                                                    phi_22812_ = true;
                                                } else {
                                                    phi_22812_ = (1f <= _e5675);
                                                }
                                                let _e5679 = phi_22812_;
                                                let _e5680 = select(_e5675, 1f, _e5679);
                                                let _e5684 = ((_e5680 * _e5680) * (3f - (2f * _e5680)));
                                                let _e5688 = (_e5660 / ((_e4941.member_1.x * sqrt(_e4941.member_1.x)) + _e2680));
                                                let _e5690 = log((_e4941.member_1.x / _e2857));
                                                let _e5695 = ((_e4941.member_1.y - (6.2831855f * floor((_e4941.member_1.y * 0.15915494f)))) * 0.15915494f);
                                                if (_e5684 < 1f) {
                                                    let _e5697 = (_e5667 * 0.618034f);
                                                    let _e5704 = function_4((_e5690 + (2.7f * (_e5697 - floor(_e5697)))), _e5695, (_e5668 * _e5688), _e5656, _e2530);
                                                    phi_10901_ = ((1f - _e5684) * _e5704);
                                                } else {
                                                    phi_10901_ = 0f;
                                                }
                                                let _e5707 = phi_10901_;
                                                if (_e5684 > 0f) {
                                                    let _e5710 = ((_e5667 + 1f) * 0.618034f);
                                                    let _e5717 = function_4((_e5690 + (2.7f * (_e5710 - floor(_e5710)))), _e5695, ((_e5668 - 1f) * _e5688), _e5656, _e2530);
                                                    phi_10919_ = (_e5707 + (_e5684 * _e5717));
                                                } else {
                                                    phi_10919_ = _e5707;
                                                }
                                                let _e5721 = phi_10919_;
                                                let _e5727 = (_e5721 / sqrt((1f - ((2f * _e5684) * (1f - _e5684)))));
                                                let _e5730 = (_e4941.member_1.x / (5.5f + (1.16f * _e2857)));
                                                let _e5731 = (_e5730 * _e5730);
                                                let _e5732 = (_e5731 * _e5731);
                                                let _e5739 = (5f * (1f - (_e4941.member_1.x / _e2862)));
                                                if (_e5739 != _e5739) {
                                                    phi_22845_ = true;
                                                } else {
                                                    phi_22845_ = (0f >= _e5739);
                                                }
                                                let _e5743 = phi_22845_;
                                                let _e5744 = select(_e5739, 0f, _e5743);
                                                if (_e5744 != _e5744) {
                                                    phi_22860_ = true;
                                                } else {
                                                    phi_22860_ = (1f <= _e5744);
                                                }
                                                let _e5748 = phi_22860_;
                                                let _e5749 = select(_e5744, 1f, _e5748);
                                                let _e5763 = exp2((2.85f * _e5727));
                                                let _e5769 = function_2(((_e4941.member_1.z * sqrt(sqrt(((((17.651384f * _e5615) * _e5615) * _e5615) * select(_e5620, 0f, _e5624))))) * (1.02f + (0.09f * _e5727))));
                                                phi_10964_ = (_e5769 * ((0.36f + ((1.51f * _e5763) / (1f + (0.095f * _e5763)))) * ((0.035f + (0.965f / (1f + (_e5732 * _e5732)))) * ((_e5749 * _e5749) * (3f - (2f * _e5749))))));
                                            }
                                            let _e6077 = phi_10964_;
                                            phi_10976_ = (_e5610 + _e6077);
                                        } else {
                                            phi_10976_ = _e5610;
                                        }
                                        let _e6080 = phi_10976_;
                                        phi_10977_ = _e6080;
                                    } else {
                                        phi_10977_ = _e5610;
                                    }
                                    let _e6082 = phi_10977_;
                                    phi_10978_ = _e6082;
                                }
                                let _e6088 = phi_10978_;
                                if _e4945 {
                                    if _e656 {
                                        phi_11040_ = (1f - _e4941.member.w);
                                    } else {
                                        if (_e4941.member.x <= 0f) {
                                            phi_11034_ = f32();
                                            phi_11035_ = true;
                                        } else {
                                            if (_e655 < 0.5f) {
                                                phi_11032_ = f32();
                                                phi_11033_ = true;
                                            } else {
                                                let _e6092 = (_e655 > 1.5f);
                                                if _e6092 {
                                                    phi_11031_ = f32();
                                                } else {
                                                    if (_e2525 > 0.5f) {
                                                        phi_11030_ = 0f;
                                                    } else {
                                                        let _e6094 = (15f + _e2857);
                                                        if (_e6094 != _e6094) {
                                                            phi_22881_ = true;
                                                        } else {
                                                            phi_22881_ = (18f >= _e6094);
                                                        }
                                                        let _e6098 = phi_22881_;
                                                        let _e6099 = select(_e6094, 18f, _e6098);
                                                        let _e6102 = ((_e4941.member.x - _e6099) / (42f - _e6099));
                                                        if (_e6102 != _e6102) {
                                                            phi_22900_ = true;
                                                        } else {
                                                            phi_22900_ = (0f >= _e6102);
                                                        }
                                                        let _e6106 = phi_22900_;
                                                        let _e6107 = select(_e6102, 0f, _e6106);
                                                        if (_e6107 != _e6107) {
                                                            phi_22915_ = true;
                                                        } else {
                                                            phi_22915_ = (1f <= _e6107);
                                                        }
                                                        let _e6111 = phi_22915_;
                                                        let _e6112 = select(_e6107, 1f, _e6111);
                                                        phi_11030_ = ((_e6112 * _e6112) * (3f - (2f * _e6112)));
                                                    }
                                                    let _e6118 = phi_11030_;
                                                    phi_11031_ = _e6118;
                                                }
                                                let _e6120 = phi_11031_;
                                                phi_11032_ = _e6120;
                                                phi_11033_ = _e6092;
                                            }
                                            let _e6122 = phi_11032_;
                                            let _e6124 = phi_11033_;
                                            phi_11034_ = _e6122;
                                            phi_11035_ = _e6124;
                                        }
                                        let _e6126 = phi_11034_;
                                        let _e6128 = phi_11035_;
                                        phi_11040_ = select(_e6126, 1f, _e6128);
                                    }
                                    let _e6133 = phi_11040_;
                                    if (_e6133 > 0f) {
                                        if _e2526 {
                                            let _e6142 = (((0.042f * _e4941.member_1.x) + (0.247f * _e4941.member_1.y)) + (0.968f * _e4941.member_1.z));
                                            let _e6147 = (0.245f + (0.39f * exp2(((-68f * _e6142) * _e6142))));
                                            let _e6150 = ((0.38f - abs(_e6142)) * 9f);
                                            if (_e6150 != _e6150) {
                                                phi_23103_ = true;
                                            } else {
                                                phi_23103_ = (0f >= _e6150);
                                            }
                                            let _e6154 = phi_23103_;
                                            let _e6155 = select(_e6150, 0f, _e6154);
                                            if (_e6155 != _e6155) {
                                                phi_23118_ = true;
                                            } else {
                                                phi_23118_ = (1f <= _e6155);
                                            }
                                            let _e6159 = phi_23118_;
                                            let _e6160 = select(_e6155, 1f, _e6159);
                                            let _e6164 = ((_e6160 * _e6160) * (3f - (2f * _e6160)));
                                            if (_e6164 <= 0f) {
                                                phi_23088_ = vec3<f32>(0f, 0f, 0f);
                                            } else {
                                                let _e6175 = (atan2(((0.969f * _e4941.member_1.y) - (0.247f * _e4941.member_1.z)), (((0.9991f * _e4941.member_1.x) - (0.0104f * _e4941.member_1.y)) - (0.0407f * _e4941.member_1.z))) * 0.15915494f);
                                                let _e6177 = (_e6175 + (0.12f * _e6142));
                                                let _e6179 = (1.32f - (_e5139 * 16.5f));
                                                if (_e6179 != _e6179) {
                                                    phi_23163_ = true;
                                                } else {
                                                    phi_23163_ = (0f >= _e6179);
                                                }
                                                let _e6183 = phi_23163_;
                                                let _e6184 = select(_e6179, 0f, _e6183);
                                                if (_e6184 != _e6184) {
                                                    phi_23178_ = true;
                                                } else {
                                                    phi_23178_ = (1f <= _e6184);
                                                }
                                                let _e6188 = phi_23178_;
                                                let _e6189 = select(_e6184, 1f, _e6188);
                                                let _e6193 = ((_e6189 * _e6189) * (3f - (2f * _e6189)));
                                                if (_e6193 <= 0f) {
                                                    phi_23148_ = 0f;
                                                } else {
                                                    let _e6200 = function_1(((_e6142 * 11f) + 13.690001f), ((_e6177 - floor(_e6177)) * 37f), 37f);
                                                    phi_23148_ = (_e6193 * (_e6200 - 0.5f));
                                                }
                                                let _e6204 = phi_23148_;
                                                let _e6206 = (_e6142 + (0.084f * _e6204));
                                                let _e6208 = (_e6175 - (0.16f * _e6206));
                                                let _e6210 = (1.32f - (_e5139 * 43.5f));
                                                if (_e6210 != _e6210) {
                                                    phi_23227_ = true;
                                                } else {
                                                    phi_23227_ = (0f >= _e6210);
                                                }
                                                let _e6214 = phi_23227_;
                                                let _e6215 = select(_e6210, 0f, _e6214);
                                                if (_e6215 != _e6215) {
                                                    phi_23242_ = true;
                                                } else {
                                                    phi_23242_ = (1f <= _e6215);
                                                }
                                                let _e6219 = phi_23242_;
                                                let _e6220 = select(_e6215, 1f, _e6219);
                                                let _e6224 = ((_e6220 * _e6220) * (3f - (2f * _e6220)));
                                                if (_e6224 <= 0f) {
                                                    phi_23212_ = 0f;
                                                } else {
                                                    let _e6231 = function_1(((_e6206 * 29f) + 34.41f), ((_e6208 - floor(_e6208)) * 93f), 93f);
                                                    phi_23212_ = (_e6224 * (_e6231 - 0.5f));
                                                }
                                                let _e6235 = phi_23212_;
                                                let _e6237 = (_e6206 + (0.032f * _e6235));
                                                let _e6239 = (_e6175 + (0.007f * _e6235));
                                                let _e6241 = (_e6239 + (0.1f * _e6206));
                                                let _e6243 = (1.32f - (_e5139 * 114f));
                                                if (_e6243 != _e6243) {
                                                    phi_23291_ = true;
                                                } else {
                                                    phi_23291_ = (0f >= _e6243);
                                                }
                                                let _e6247 = phi_23291_;
                                                let _e6248 = select(_e6243, 0f, _e6247);
                                                if (_e6248 != _e6248) {
                                                    phi_23306_ = true;
                                                } else {
                                                    phi_23306_ = (1f <= _e6248);
                                                }
                                                let _e6252 = phi_23306_;
                                                let _e6253 = select(_e6248, 1f, _e6252);
                                                let _e6257 = ((_e6253 * _e6253) * (3f - (2f * _e6253)));
                                                if (_e6257 <= 0f) {
                                                    phi_23276_ = 0f;
                                                } else {
                                                    let _e6264 = function_1(((_e6237 * 76f) + 66.23f), ((_e6241 - floor(_e6241)) * 179f), 179f);
                                                    phi_23276_ = (_e6257 * (_e6264 - 0.5f));
                                                }
                                                let _e6268 = phi_23276_;
                                                let _e6270 = (_e6237 + (0.012f * _e6268));
                                                let _e6272 = (_e6239 - (0.18f * _e6237));
                                                let _e6274 = (1.32f - (_e5139 * 258f));
                                                if (_e6274 != _e6274) {
                                                    phi_23355_ = true;
                                                } else {
                                                    phi_23355_ = (0f >= _e6274);
                                                }
                                                let _e6278 = phi_23355_;
                                                let _e6279 = select(_e6274, 0f, _e6278);
                                                if (_e6279 != _e6279) {
                                                    phi_23370_ = true;
                                                } else {
                                                    phi_23370_ = (1f <= _e6279);
                                                }
                                                let _e6283 = phi_23370_;
                                                let _e6284 = select(_e6279, 1f, _e6283);
                                                let _e6288 = ((_e6284 * _e6284) * (3f - (2f * _e6284)));
                                                if (_e6288 <= 0f) {
                                                    phi_23340_ = 0f;
                                                } else {
                                                    let _e6295 = function_1(((_e6270 * 172f) + 159.47f), ((_e6272 - floor(_e6272)) * 431f), 431f);
                                                    phi_23340_ = (_e6288 * (_e6295 - 0.5f));
                                                }
                                                let _e6299 = phi_23340_;
                                                let _e6303 = (1.32f - (_e5139 * 571.5f));
                                                if (_e6303 != _e6303) {
                                                    phi_23419_ = true;
                                                } else {
                                                    phi_23419_ = (0f >= _e6303);
                                                }
                                                let _e6307 = phi_23419_;
                                                let _e6308 = select(_e6303, 0f, _e6307);
                                                if (_e6308 != _e6308) {
                                                    phi_23434_ = true;
                                                } else {
                                                    phi_23434_ = (1f <= _e6308);
                                                }
                                                let _e6312 = phi_23434_;
                                                let _e6313 = select(_e6308, 1f, _e6312);
                                                let _e6317 = ((_e6313 * _e6313) * (3f - (2f * _e6313)));
                                                if (_e6317 <= 0f) {
                                                    phi_23404_ = 0f;
                                                } else {
                                                    let _e6324 = function_1((((_e6270 + (0.004f * _e6299)) * 381f) + 368.89f), ((_e6239 - floor(_e6239)) * 997f), 997f);
                                                    phi_23404_ = (_e6317 * (_e6324 - 0.5f));
                                                }
                                                let _e6328 = phi_23404_;
                                                let _e6330 = (_e6239 + (0.11f * _e6270));
                                                let _e6332 = (1.32f - (_e5139 * 1189.5f));
                                                if (_e6332 != _e6332) {
                                                    phi_23483_ = true;
                                                } else {
                                                    phi_23483_ = (0f >= _e6332);
                                                }
                                                let _e6336 = phi_23483_;
                                                let _e6337 = select(_e6332, 0f, _e6336);
                                                if (_e6337 != _e6337) {
                                                    phi_23498_ = true;
                                                } else {
                                                    phi_23498_ = (1f <= _e6337);
                                                }
                                                let _e6341 = phi_23498_;
                                                let _e6342 = select(_e6337, 1f, _e6341);
                                                let _e6346 = ((_e6342 * _e6342) * (3f - (2f * _e6342)));
                                                if (_e6346 <= 0f) {
                                                    phi_23468_ = 0f;
                                                } else {
                                                    let _e6353 = function_1(((_e6270 * 793f) + 1051.91f), ((_e6330 - floor(_e6330)) * 2843f), 2843f);
                                                    phi_23468_ = (_e6346 * (_e6353 - 0.5f));
                                                }
                                                let _e6357 = phi_23468_;
                                                let _e6377 = ((((1.65f * _e6268) + (1.35f * _e6299)) + (0.98f * _e6328)) + (0.71f * _e6357));
                                                let _e6381 = ((_e6270 + (0.005f * _e6299)) + (0.002f * _e6328));
                                                let _e6386 = (((_e6381 - 0.046f) + (0.092f * _e6204)) + (0.039f * _e6235));
                                                let _e6400 = exp2((_e6377 - (((2.8f + _e6377) * exp2(((-2450f * _e6381) * _e6381))) + ((1.3f - (1.8f * _e6235)) * exp2(((-6150f * _e6386) * _e6386))))));
                                                let _e6402 = ((0.029f * exp2(((((-99f * _e6237) * _e6237) + (1.9f * _e6235)) + (1.4f * _e6204)))) * _e6400);
                                                let _e6406 = ((0.009f * exp2(((((-28f * _e6206) * _e6206) + (1.65f * _e6204)) + _e6235))) * (0.48f + (0.52f * _e6400)));
                                                phi_23088_ = vec3<f32>((((0.84f * _e6402) + (0.49f * _e6406)) * _e6164), (((0.91f * _e6402) + (0.65f * _e6406)) * _e6164), ((_e6402 + _e6406) * _e6164));
                                            }
                                            let _e6419 = phi_23088_;
                                            let _e6426 = abs(_e4941.member_1.x);
                                            let _e6428 = ((_e6426 - 0.23f) * 5f);
                                            if (_e6428 != _e6428) {
                                                phi_23650_ = true;
                                            } else {
                                                phi_23650_ = (0f >= _e6428);
                                            }
                                            let _e6432 = phi_23650_;
                                            let _e6433 = select(_e6428, 0f, _e6432);
                                            if (_e6433 != _e6433) {
                                                phi_23665_ = true;
                                            } else {
                                                phi_23665_ = (1f <= _e6433);
                                            }
                                            let _e6437 = phi_23665_;
                                            let _e6438 = select(_e6433, 1f, _e6437);
                                            let _e6442 = ((_e6438 * _e6438) * (3f - (2f * _e6438)));
                                            if (_e6442 <= 0f) {
                                                phi_23630_ = vec3<f32>();
                                                phi_23631_ = true;
                                            } else {
                                                let _e6447 = ((_e4941.member_1.y * 89f) + select(-141f, 141f, (_e4941.member_1.x > 0f)));
                                                let _e6449 = ((_e4941.member_1.z * 89f) + 1691f);
                                                let _e6450 = floor(_e6447);
                                                let _e6451 = floor(_e6449);
                                                let _e6452 = function_(_e6450, _e6451);
                                                let _e6454 = ((_e6147 - _e6452) * 16f);
                                                if (_e6454 != _e6454) {
                                                    phi_23690_ = true;
                                                } else {
                                                    phi_23690_ = (0f >= _e6454);
                                                }
                                                let _e6458 = phi_23690_;
                                                let _e6459 = select(_e6454, 0f, _e6458);
                                                if (_e6459 != _e6459) {
                                                    phi_23705_ = true;
                                                } else {
                                                    phi_23705_ = (1f <= _e6459);
                                                }
                                                let _e6463 = phi_23705_;
                                                let _e6464 = select(_e6459, 1f, _e6463);
                                                let _e6468 = ((_e6464 * _e6464) * (3f - (2f * _e6464)));
                                                if (_e6468 <= 0f) {
                                                    phi_23624_ = vec3<f32>();
                                                    phi_23625_ = true;
                                                } else {
                                                    let _e6472 = function_((_e6450 + 31f), (_e6451 - 97f));
                                                    let _e6473 = (_e6472 * _e6472);
                                                    let _e6475 = ((_e6473 * _e6473) * _e6473);
                                                    let _e6477 = (0.00039f + (0.00054f * _e6475));
                                                    let _e6479 = (0.0015f + (0.00145f * _e6475));
                                                    let _e6480 = (_e6479 * 89f);
                                                    let _e6482 = (1f - (_e6479 * 178f));
                                                    let _e6486 = function_((_e6450 + 73f), _e6451);
                                                    let _e6488 = (((_e6447 - _e6450) - _e6480) - (_e6482 * _e6486));
                                                    let _e6493 = function_(_e6450, (_e6451 + 59f));
                                                    let _e6495 = (((_e6449 - _e6451) - _e6480) - (_e6482 * _e6493));
                                                    let _e6500 = (((_e4941.member_1.y * (_e6488 * 0.011235955f)) + (_e4941.member_1.z * (_e6495 * 0.011235955f))) / _e4941.member_1.x);
                                                    let _e6506 = ((0.00012624668f * ((_e6488 * _e6488) + (_e6495 * _e6495))) + (_e6500 * _e6500));
                                                    let _e6507 = (_e6479 * _e6479);
                                                    let _e6508 = (_e6506 >= _e6507);
                                                    if _e6508 {
                                                        phi_23622_ = vec3<f32>();
                                                    } else {
                                                        let _e6509 = (_e6477 * _e6477);
                                                        let _e6512 = (_e6509 + ((0.27f * _e5139) * _e5139));
                                                        let _e6515 = (2.5f * (1f - (_e6506 / _e6507)));
                                                        if (_e6515 != _e6515) {
                                                            phi_23730_ = true;
                                                        } else {
                                                            phi_23730_ = (0f >= _e6515);
                                                        }
                                                        let _e6519 = phi_23730_;
                                                        let _e6520 = select(_e6515, 0f, _e6519);
                                                        if (_e6520 != _e6520) {
                                                            phi_23745_ = true;
                                                        } else {
                                                            phi_23745_ = (1f <= _e6520);
                                                        }
                                                        let _e6524 = phi_23745_;
                                                        let _e6525 = select(_e6520, 1f, _e6524);
                                                        let _e6540 = function_((_e6450 - 53f), (_e6451 + 29f));
                                                        let _e6541 = (_e6540 - 0.63f);
                                                        let _e6552 = ((((((((0.052f + (0.48f * _e6475)) * _e6509) / _e6512) * exp2(((-0.72135f * _e6506) / _e6512))) * ((_e6525 * _e6525) * (3f - (2f * _e6525)))) * _e6468) * _e6442) * _e6426);
                                                        phi_23622_ = vec3<f32>(((1f + (0.48f * _e6541)) * _e6552), ((1f - ((0.32f * _e6541) * _e6541)) * _e6552), ((1f - (0.85f * _e6541)) * _e6552));
                                                    }
                                                    let _e6558 = phi_23622_;
                                                    phi_23624_ = _e6558;
                                                    phi_23625_ = _e6508;
                                                }
                                                let _e6560 = phi_23624_;
                                                let _e6562 = phi_23625_;
                                                phi_23630_ = _e6560;
                                                phi_23631_ = _e6562;
                                            }
                                            let _e6564 = phi_23630_;
                                            let _e6566 = phi_23631_;
                                            let _e6568 = select(_e6564, vec3<f32>(0f, 0f, 0f), vec3(_e6566));
                                            let _e6575 = abs(_e4941.member_1.y);
                                            let _e6577 = ((_e6575 - 0.23f) * 5f);
                                            if (_e6577 != _e6577) {
                                                phi_23893_ = true;
                                            } else {
                                                phi_23893_ = (0f >= _e6577);
                                            }
                                            let _e6581 = phi_23893_;
                                            let _e6582 = select(_e6577, 0f, _e6581);
                                            if (_e6582 != _e6582) {
                                                phi_23908_ = true;
                                            } else {
                                                phi_23908_ = (1f <= _e6582);
                                            }
                                            let _e6586 = phi_23908_;
                                            let _e6587 = select(_e6582, 1f, _e6586);
                                            let _e6591 = ((_e6587 * _e6587) * (3f - (2f * _e6587)));
                                            if (_e6591 <= 0f) {
                                                phi_23873_ = vec3<f32>();
                                                phi_23874_ = true;
                                            } else {
                                                let _e6596 = ((_e4941.member_1.z * 103f) + select(-141f, 141f, (_e4941.member_1.y > 0f)));
                                                let _e6598 = ((_e4941.member_1.x * 103f) + 1957f);
                                                let _e6599 = floor(_e6596);
                                                let _e6600 = floor(_e6598);
                                                let _e6601 = function_(_e6599, _e6600);
                                                let _e6603 = ((_e6147 - _e6601) * 16f);
                                                if (_e6603 != _e6603) {
                                                    phi_23933_ = true;
                                                } else {
                                                    phi_23933_ = (0f >= _e6603);
                                                }
                                                let _e6607 = phi_23933_;
                                                let _e6608 = select(_e6603, 0f, _e6607);
                                                if (_e6608 != _e6608) {
                                                    phi_23948_ = true;
                                                } else {
                                                    phi_23948_ = (1f <= _e6608);
                                                }
                                                let _e6612 = phi_23948_;
                                                let _e6613 = select(_e6608, 1f, _e6612);
                                                let _e6617 = ((_e6613 * _e6613) * (3f - (2f * _e6613)));
                                                if (_e6617 <= 0f) {
                                                    phi_23867_ = vec3<f32>();
                                                    phi_23868_ = true;
                                                } else {
                                                    let _e6621 = function_((_e6599 + 31f), (_e6600 - 97f));
                                                    let _e6622 = (_e6621 * _e6621);
                                                    let _e6624 = ((_e6622 * _e6622) * _e6622);
                                                    let _e6626 = (0.00039f + (0.00054f * _e6624));
                                                    let _e6628 = (0.0015f + (0.00145f * _e6624));
                                                    let _e6629 = (_e6628 * 103f);
                                                    let _e6631 = (1f - (_e6628 * 206f));
                                                    let _e6635 = function_((_e6599 + 73f), _e6600);
                                                    let _e6637 = (((_e6596 - _e6599) - _e6629) - (_e6631 * _e6635));
                                                    let _e6642 = function_(_e6599, (_e6600 + 59f));
                                                    let _e6644 = (((_e6598 - _e6600) - _e6629) - (_e6631 * _e6642));
                                                    let _e6649 = (((_e4941.member_1.z * (_e6637 * 0.009708738f)) + (_e4941.member_1.x * (_e6644 * 0.009708738f))) / _e4941.member_1.y);
                                                    let _e6655 = ((0.000094259594f * ((_e6637 * _e6637) + (_e6644 * _e6644))) + (_e6649 * _e6649));
                                                    let _e6656 = (_e6628 * _e6628);
                                                    let _e6657 = (_e6655 >= _e6656);
                                                    if _e6657 {
                                                        phi_23865_ = vec3<f32>();
                                                    } else {
                                                        let _e6658 = (_e6626 * _e6626);
                                                        let _e6661 = (_e6658 + ((0.27f * _e5139) * _e5139));
                                                        let _e6664 = (2.5f * (1f - (_e6655 / _e6656)));
                                                        if (_e6664 != _e6664) {
                                                            phi_23973_ = true;
                                                        } else {
                                                            phi_23973_ = (0f >= _e6664);
                                                        }
                                                        let _e6668 = phi_23973_;
                                                        let _e6669 = select(_e6664, 0f, _e6668);
                                                        if (_e6669 != _e6669) {
                                                            phi_23988_ = true;
                                                        } else {
                                                            phi_23988_ = (1f <= _e6669);
                                                        }
                                                        let _e6673 = phi_23988_;
                                                        let _e6674 = select(_e6669, 1f, _e6673);
                                                        let _e6689 = function_((_e6599 - 53f), (_e6600 + 29f));
                                                        let _e6690 = (_e6689 - 0.63f);
                                                        let _e6701 = ((((((((0.052f + (0.48f * _e6624)) * _e6658) / _e6661) * exp2(((-0.72135f * _e6655) / _e6661))) * ((_e6674 * _e6674) * (3f - (2f * _e6674)))) * _e6617) * _e6591) * _e6575);
                                                        phi_23865_ = vec3<f32>(((1f + (0.48f * _e6690)) * _e6701), ((1f - ((0.32f * _e6690) * _e6690)) * _e6701), ((1f - (0.85f * _e6690)) * _e6701));
                                                    }
                                                    let _e6707 = phi_23865_;
                                                    phi_23867_ = _e6707;
                                                    phi_23868_ = _e6657;
                                                }
                                                let _e6709 = phi_23867_;
                                                let _e6711 = phi_23868_;
                                                phi_23873_ = _e6709;
                                                phi_23874_ = _e6711;
                                            }
                                            let _e6713 = phi_23873_;
                                            let _e6715 = phi_23874_;
                                            let _e6717 = select(_e6713, vec3<f32>(0f, 0f, 0f), vec3(_e6715));
                                            let _e6724 = abs(_e4941.member_1.z);
                                            let _e6726 = ((_e6724 - 0.23f) * 5f);
                                            if (_e6726 != _e6726) {
                                                phi_24136_ = true;
                                            } else {
                                                phi_24136_ = (0f >= _e6726);
                                            }
                                            let _e6730 = phi_24136_;
                                            let _e6731 = select(_e6726, 0f, _e6730);
                                            if (_e6731 != _e6731) {
                                                phi_24151_ = true;
                                            } else {
                                                phi_24151_ = (1f <= _e6731);
                                            }
                                            let _e6735 = phi_24151_;
                                            let _e6736 = select(_e6731, 1f, _e6735);
                                            let _e6740 = ((_e6736 * _e6736) * (3f - (2f * _e6736)));
                                            if (_e6740 <= 0f) {
                                                phi_24116_ = vec3<f32>();
                                                phi_24117_ = true;
                                            } else {
                                                let _e6745 = ((_e4941.member_1.x * 76f) + select(-141f, 141f, (_e4941.member_1.z > 0f)));
                                                let _e6747 = ((_e4941.member_1.y * 76f) + 1444f);
                                                let _e6748 = floor(_e6745);
                                                let _e6749 = floor(_e6747);
                                                let _e6750 = function_(_e6748, _e6749);
                                                let _e6752 = ((_e6147 - _e6750) * 16f);
                                                if (_e6752 != _e6752) {
                                                    phi_24176_ = true;
                                                } else {
                                                    phi_24176_ = (0f >= _e6752);
                                                }
                                                let _e6756 = phi_24176_;
                                                let _e6757 = select(_e6752, 0f, _e6756);
                                                if (_e6757 != _e6757) {
                                                    phi_24191_ = true;
                                                } else {
                                                    phi_24191_ = (1f <= _e6757);
                                                }
                                                let _e6761 = phi_24191_;
                                                let _e6762 = select(_e6757, 1f, _e6761);
                                                let _e6766 = ((_e6762 * _e6762) * (3f - (2f * _e6762)));
                                                if (_e6766 <= 0f) {
                                                    phi_24110_ = vec3<f32>();
                                                    phi_24111_ = true;
                                                } else {
                                                    let _e6770 = function_((_e6748 + 31f), (_e6749 - 97f));
                                                    let _e6771 = (_e6770 * _e6770);
                                                    let _e6773 = ((_e6771 * _e6771) * _e6771);
                                                    let _e6775 = (0.00039f + (0.00054f * _e6773));
                                                    let _e6777 = (0.0015f + (0.00145f * _e6773));
                                                    let _e6778 = (_e6777 * 76f);
                                                    let _e6780 = (1f - (_e6777 * 152f));
                                                    let _e6784 = function_((_e6748 + 73f), _e6749);
                                                    let _e6786 = (((_e6745 - _e6748) - _e6778) - (_e6780 * _e6784));
                                                    let _e6791 = function_(_e6748, (_e6749 + 59f));
                                                    let _e6793 = (((_e6747 - _e6749) - _e6778) - (_e6780 * _e6791));
                                                    let _e6798 = (((_e4941.member_1.x * (_e6786 * 0.013157895f)) + (_e4941.member_1.y * (_e6793 * 0.013157895f))) / _e4941.member_1.z);
                                                    let _e6804 = ((0.0001731302f * ((_e6786 * _e6786) + (_e6793 * _e6793))) + (_e6798 * _e6798));
                                                    let _e6805 = (_e6777 * _e6777);
                                                    let _e6806 = (_e6804 >= _e6805);
                                                    if _e6806 {
                                                        phi_24108_ = vec3<f32>();
                                                    } else {
                                                        let _e6807 = (_e6775 * _e6775);
                                                        let _e6810 = (_e6807 + ((0.27f * _e5139) * _e5139));
                                                        let _e6813 = (2.5f * (1f - (_e6804 / _e6805)));
                                                        if (_e6813 != _e6813) {
                                                            phi_24216_ = true;
                                                        } else {
                                                            phi_24216_ = (0f >= _e6813);
                                                        }
                                                        let _e6817 = phi_24216_;
                                                        let _e6818 = select(_e6813, 0f, _e6817);
                                                        if (_e6818 != _e6818) {
                                                            phi_24231_ = true;
                                                        } else {
                                                            phi_24231_ = (1f <= _e6818);
                                                        }
                                                        let _e6822 = phi_24231_;
                                                        let _e6823 = select(_e6818, 1f, _e6822);
                                                        let _e6838 = function_((_e6748 - 53f), (_e6749 + 29f));
                                                        let _e6839 = (_e6838 - 0.63f);
                                                        let _e6850 = ((((((((0.052f + (0.48f * _e6773)) * _e6807) / _e6810) * exp2(((-0.72135f * _e6804) / _e6810))) * ((_e6823 * _e6823) * (3f - (2f * _e6823)))) * _e6766) * _e6740) * _e6724);
                                                        phi_24108_ = vec3<f32>(((1f + (0.48f * _e6839)) * _e6850), ((1f - ((0.32f * _e6839) * _e6839)) * _e6850), ((1f - (0.85f * _e6839)) * _e6850));
                                                    }
                                                    let _e6856 = phi_24108_;
                                                    phi_24110_ = _e6856;
                                                    phi_24111_ = _e6806;
                                                }
                                                let _e6858 = phi_24110_;
                                                let _e6860 = phi_24111_;
                                                phi_24116_ = _e6858;
                                                phi_24117_ = _e6860;
                                            }
                                            let _e6862 = phi_24116_;
                                            let _e6864 = phi_24117_;
                                            phi_11068_ = (_e5132 + (vec3<f32>((((0.0031f + _e6419.x) + _e6568.x) + _e6717.x), (((0.0047f + _e6419.y) + _e6568.y) + _e6717.y), (((0.0078f + _e6419.z) + _e6568.z) + _e6717.z)) + select(_e6862, vec3<f32>(0f, 0f, 0f), vec3(_e6864))));
                                        } else {
                                            phi_11068_ = _e5132;
                                        }
                                        let _e6871 = phi_11068_;
                                        phi_11084_ = vec3<f32>((_e6088.x + (_e6871.x * _e6133)), (_e6088.y + (_e6871.y * _e6133)), (_e6088.z + (_e6871.z * _e6133)));
                                    } else {
                                        phi_11084_ = _e6088;
                                    }
                                    let _e6886 = phi_11084_;
                                    phi_11085_ = _e6886;
                                } else {
                                    phi_11085_ = _e6088;
                                }
                                let _e6888 = phi_11085_;
                                let _e6891 = select(0f, _e6888.x, (_e6888.x > 0f));
                                let _e6894 = select(0f, _e6888.y, (_e6888.y > 0f));
                                let _e6897 = select(0f, _e6888.z, (_e6888.z > 0f));
                                phi_26361_ = _e4721;
                                phi_7742_ = vec3<f32>((_e2659.x + select(65504f, _e6891, (_e6891 < 65504f))), (_e2659.y + select(65504f, _e6894, (_e6894 < 65504f))), (_e2659.z + select(65504f, _e6897, (_e6897 < 65504f))));
                                phi_7745_ = vec2<f32>(-(_e2661.y), _e2661.x);
                                phi_7747_ = (_e2663 + 1u);
                            } else {
                                phi_26361_ = _e2657;
                                phi_7742_ = vec3<f32>();
                                phi_7745_ = vec2<f32>();
                                phi_7747_ = u32();
                            }
                            let _e6915 = phi_26361_;
                            let _e6917 = phi_7742_;
                            let _e6919 = phi_7745_;
                            let _e6921 = phi_7747_;
                            continue;
                            continuing {
                                phi_26069_ = _e6915;
                                phi_7741_ = _e6917;
                                phi_7744_ = _e6919;
                                phi_7746_ = _e6921;
                                phi_26360_ = _e6915;
                                break if !(_e2664);
                            }
                        }
                        let _e6924 = phi_26360_;
                        if _e6924 {
                            break;
                        }
                        let _e6926 = local_61;
                        let _e6930 = local_62;
                        let _e6934 = local_63;
                        phi_11152_ = vec3<f32>(((_e2516 + _e6926.x) * 0.2f), ((_e2518 + _e6930.y) * 0.2f), ((_e2520 + _e6934.z) * 0.2f));
                    } else {
                        phi_11152_ = vec3<f32>();
                    }
                    let _e6942 = phi_11152_;
                    phi_11154_ = _e6942;
                    phi_11155_ = !(_e2655);
                } else {
                    phi_11154_ = vec3<f32>();
                    phi_11155_ = true;
                }
                let _e6945 = phi_11154_;
                let _e6947 = phi_11155_;
                phi_11156_ = _e6945;
                phi_11157_ = _e6947;
            } else {
                phi_11156_ = vec3<f32>();
                phi_11157_ = true;
            }
            let _e6949 = phi_11156_;
            let _e6951 = phi_11157_;
            let _e6953 = select(_e6949, vec3<f32>(_e2516, _e2518, _e2520), vec3(_e6951));
            global_6 = vec4<f32>(_e6953.x, _e6953.y, _e6953.z, 1f);
            break;
        }
    }
    return;
}

fn function_11() {
    let _e391 = global;
    let _e396 = textureDimensions(global_9, 0u);
    let _e399 = ((_e391.x * 2f) - 0.5f);
    let _e400 = ((_e391.y * 2f) - 0.5f);
    let _e402 = select(0f, _e399, (_e399 > 0f));
    let _e404 = select(0f, _e400, (_e400 > 0f));
    let _e411 = select(0i, select(select(i32(_e402), i32(-2147483648), (_e402 < -2147483600f)), 2147483647i, (_e402 > 2147483500f)), (_e402 == _e402));
    let _e418 = select(0i, select(select(i32(_e404), i32(-2147483648), (_e404 < -2147483600f)), 2147483647i, (_e404 > 2147483500f)), (_e404 == _e404));
    let _e419 = (_e411 + 1i);
    let _e420 = (_e418 + 1i);
    let _e423 = (bitcast<i32>(_e396.x) - 1i);
    let _e424 = (bitcast<i32>(_e396.y) - 1i);
    let _e426 = select(_e423, _e419, (_e419 < _e423));
    let _e428 = select(_e424, _e420, (_e420 < _e424));
    let _e431 = (_e402 - f32(_e411));
    let _e432 = (_e404 - f32(_e418));
    let _e434 = textureLoad(global_9, vec2<i32>(_e411, _e418), 0u);
    let _e436 = textureLoad(global_9, vec2<i32>(_e426, _e418), 0u);
    let _e437 = (1f - _e431);
    let _e459 = textureLoad(global_9, vec2<i32>(_e411, _e428), 0u);
    let _e461 = textureLoad(global_9, vec2<i32>(_e426, _e428), 0u);
    let _e482 = (1f - _e432);
    global_10 = vec4<f32>(((((_e434.x * _e437) + (_e436.x * _e431)) * _e482) + (((_e459.x * _e437) + (_e461.x * _e431)) * _e432)), ((((_e434.y * _e437) + (_e436.y * _e431)) * _e482) + (((_e459.y * _e437) + (_e461.y * _e431)) * _e432)), ((((_e434.z * _e437) + (_e436.z * _e431)) * _e482) + (((_e459.z * _e437) + (_e461.z * _e431)) * _e432)), ((((_e434.w * _e437) + (_e436.w * _e431)) * _e482) + (((_e459.w * _e437) + (_e461.w * _e431)) * _e432)));
    return;
}

fn function_12() {
    let _e391 = global_11;
    global_12 = vec4<f32>(select(-1f, 3f, (_e391 == 1u)), select(-1f, 3f, (_e391 == 2u)), 0f, 1f);
    return;
}

fn function_13() {
    var phi_24825_: bool;
    var phi_24848_: bool;
    var phi_24871_: bool;
    var phi_24894_: bool;
    var phi_11355_: vec3<f32>;
    var phi_11357_: vec3<f32>;
    var phi_11358_: bool;
    var phi_24938_: bool;
    var phi_24953_: bool;
    var phi_24913_: f32;
    var phi_24923_: f32;
    var phi_24997_: bool;
    var phi_25012_: bool;
    var phi_24972_: f32;
    var phi_24982_: f32;
    var phi_25056_: bool;
    var phi_25071_: bool;
    var phi_25031_: f32;
    var phi_25041_: f32;
    var phi_25094_: bool;
    var phi_25109_: bool;
    var phi_25124_: bool;
    var phi_25139_: bool;
    var phi_25154_: bool;
    var phi_25169_: bool;
    var phi_25184_: bool;
    var phi_25199_: bool;
    var phi_25214_: bool;
    var phi_25229_: bool;
    var phi_25252_: bool;
    var phi_25267_: bool;
    var phi_11653_: vec3<f32>;
    var phi_25282_: bool;
    var phi_25326_: bool;
    var phi_25341_: bool;
    var phi_25301_: f32;
    var phi_25311_: f32;
    var phi_25385_: bool;
    var phi_25400_: bool;
    var phi_25360_: f32;
    var phi_25370_: f32;
    var phi_25444_: bool;
    var phi_25459_: bool;
    var phi_25419_: f32;
    var phi_25429_: f32;
    var phi_11698_: vec3<f32>;
    var phi_11699_: vec3<f32>;
    var phi_11700_: bool;
    var phi_11704_: vec3<f32>;
    var phi_11705_: bool;
    var phi_11710_: vec3<f32>;

    let _e391 = global;
    let _e399 = select(0i, select(select(i32(_e391.x), i32(-2147483648), (_e391.x < -2147483600f)), 2147483647i, (_e391.x > 2147483500f)), (_e391.x == _e391.x));
    let _e407 = select(0i, select(select(i32(_e391.y), i32(-2147483648), (_e391.y < -2147483600f)), 2147483647i, (_e391.y > 2147483500f)), (_e391.y == _e391.y));
    let _e409 = textureLoad(global_13, vec2<i32>(_e399, _e407), 0u);
    let _e413 = global_1.member.member_4[0u];
    let _e414 = (_e413 <= 0.5f);
    if _e414 {
        let _e418 = global_1.member.member_4[1u];
        let _e419 = (_e418 >= 0.5f);
        if _e419 {
            let _e422 = textureDimensions(global_14, 0u);
            let _e425 = ((_e391.x * 0.5f) - 0.5f);
            let _e426 = ((_e391.y * 0.5f) - 0.5f);
            let _e428 = select(0f, _e425, (_e425 > 0f));
            let _e430 = select(0f, _e426, (_e426 > 0f));
            let _e437 = select(0i, select(select(i32(_e428), i32(-2147483648), (_e428 < -2147483600f)), 2147483647i, (_e428 > 2147483500f)), (_e428 == _e428));
            let _e444 = select(0i, select(select(i32(_e430), i32(-2147483648), (_e430 < -2147483600f)), 2147483647i, (_e430 > 2147483500f)), (_e430 == _e430));
            let _e445 = (_e437 + 1i);
            let _e446 = (_e444 + 1i);
            let _e449 = (bitcast<i32>(_e422.x) - 1i);
            let _e450 = (bitcast<i32>(_e422.y) - 1i);
            let _e452 = select(_e449, _e445, (_e445 < _e449));
            let _e454 = select(_e450, _e446, (_e446 < _e450));
            let _e457 = (_e428 - f32(_e437));
            let _e458 = (_e430 - f32(_e444));
            let _e460 = textureLoad(global_14, vec2<i32>(_e437, _e444), 0u);
            let _e462 = textureLoad(global_14, vec2<i32>(_e452, _e444), 0u);
            let _e463 = (1f - _e457);
            let _e480 = textureLoad(global_14, vec2<i32>(_e437, _e454), 0u);
            let _e482 = textureLoad(global_14, vec2<i32>(_e452, _e454), 0u);
            let _e498 = (1f - _e458);
            let _e505 = ((((_e460.x * _e463) + (_e462.x * _e457)) * _e498) + (((_e480.x * _e463) + (_e482.x * _e457)) * _e458));
            let _e506 = ((((_e460.y * _e463) + (_e462.y * _e457)) * _e498) + (((_e480.y * _e463) + (_e482.y * _e457)) * _e458));
            let _e507 = ((((_e460.z * _e463) + (_e462.z * _e457)) * _e498) + (((_e480.z * _e463) + (_e482.z * _e457)) * _e458));
            let _e513 = ((((_e505 * 0.2126f) + (_e506 * 0.7152f)) + (_e507 * 0.0722f)) - 0.4f);
            if (_e513 != _e513) {
                phi_24825_ = true;
            } else {
                phi_24825_ = (0f >= _e513);
            }
            let _e517 = phi_24825_;
            let _e518 = select(_e513, 0f, _e517);
            let _e526 = ((_e518 * _e518) / (((_e518 + 0.4f) * (_e518 + 0.55f)) * (1f + (0.28f * _e518))));
            let _e535 = textureDimensions(global_15, 0u);
            let _e538 = ((_e391.x * 0.25f) - 0.5f);
            let _e539 = ((_e391.y * 0.25f) - 0.5f);
            let _e541 = select(0f, _e538, (_e538 > 0f));
            let _e543 = select(0f, _e539, (_e539 > 0f));
            let _e550 = select(0i, select(select(i32(_e541), i32(-2147483648), (_e541 < -2147483600f)), 2147483647i, (_e541 > 2147483500f)), (_e541 == _e541));
            let _e557 = select(0i, select(select(i32(_e543), i32(-2147483648), (_e543 < -2147483600f)), 2147483647i, (_e543 > 2147483500f)), (_e543 == _e543));
            let _e558 = (_e550 + 1i);
            let _e559 = (_e557 + 1i);
            let _e562 = (bitcast<i32>(_e535.x) - 1i);
            let _e563 = (bitcast<i32>(_e535.y) - 1i);
            let _e565 = select(_e562, _e558, (_e558 < _e562));
            let _e567 = select(_e563, _e559, (_e559 < _e563));
            let _e570 = (_e541 - f32(_e550));
            let _e571 = (_e543 - f32(_e557));
            let _e573 = textureLoad(global_15, vec2<i32>(_e550, _e557), 0u);
            let _e575 = textureLoad(global_15, vec2<i32>(_e565, _e557), 0u);
            let _e576 = (1f - _e570);
            let _e593 = textureLoad(global_15, vec2<i32>(_e550, _e567), 0u);
            let _e595 = textureLoad(global_15, vec2<i32>(_e565, _e567), 0u);
            let _e611 = (1f - _e571);
            let _e618 = ((((_e573.x * _e576) + (_e575.x * _e570)) * _e611) + (((_e593.x * _e576) + (_e595.x * _e570)) * _e571));
            let _e619 = ((((_e573.y * _e576) + (_e575.y * _e570)) * _e611) + (((_e593.y * _e576) + (_e595.y * _e570)) * _e571));
            let _e620 = ((((_e573.z * _e576) + (_e575.z * _e570)) * _e611) + (((_e593.z * _e576) + (_e595.z * _e570)) * _e571));
            let _e626 = ((((_e618 * 0.2126f) + (_e619 * 0.7152f)) + (_e620 * 0.0722f)) - 0.4f);
            if (_e626 != _e626) {
                phi_24848_ = true;
            } else {
                phi_24848_ = (0f >= _e626);
            }
            let _e630 = phi_24848_;
            let _e631 = select(_e626, 0f, _e630);
            let _e639 = ((_e631 * _e631) / (((_e631 + 0.4f) * (_e631 + 0.55f)) * (1f + (0.28f * _e631))));
            let _e651 = textureDimensions(global_16, 0u);
            let _e654 = ((_e391.x * 0.125f) - 0.5f);
            let _e655 = ((_e391.y * 0.125f) - 0.5f);
            let _e657 = select(0f, _e654, (_e654 > 0f));
            let _e659 = select(0f, _e655, (_e655 > 0f));
            let _e666 = select(0i, select(select(i32(_e657), i32(-2147483648), (_e657 < -2147483600f)), 2147483647i, (_e657 > 2147483500f)), (_e657 == _e657));
            let _e673 = select(0i, select(select(i32(_e659), i32(-2147483648), (_e659 < -2147483600f)), 2147483647i, (_e659 > 2147483500f)), (_e659 == _e659));
            let _e674 = (_e666 + 1i);
            let _e675 = (_e673 + 1i);
            let _e678 = (bitcast<i32>(_e651.x) - 1i);
            let _e679 = (bitcast<i32>(_e651.y) - 1i);
            let _e681 = select(_e678, _e674, (_e674 < _e678));
            let _e683 = select(_e679, _e675, (_e675 < _e679));
            let _e686 = (_e657 - f32(_e666));
            let _e687 = (_e659 - f32(_e673));
            let _e689 = textureLoad(global_16, vec2<i32>(_e666, _e673), 0u);
            let _e691 = textureLoad(global_16, vec2<i32>(_e681, _e673), 0u);
            let _e692 = (1f - _e686);
            let _e709 = textureLoad(global_16, vec2<i32>(_e666, _e683), 0u);
            let _e711 = textureLoad(global_16, vec2<i32>(_e681, _e683), 0u);
            let _e727 = (1f - _e687);
            let _e734 = ((((_e689.x * _e692) + (_e691.x * _e686)) * _e727) + (((_e709.x * _e692) + (_e711.x * _e686)) * _e687));
            let _e735 = ((((_e689.y * _e692) + (_e691.y * _e686)) * _e727) + (((_e709.y * _e692) + (_e711.y * _e686)) * _e687));
            let _e736 = ((((_e689.z * _e692) + (_e691.z * _e686)) * _e727) + (((_e709.z * _e692) + (_e711.z * _e686)) * _e687));
            let _e742 = ((((_e734 * 0.2126f) + (_e735 * 0.7152f)) + (_e736 * 0.0722f)) - 0.4f);
            if (_e742 != _e742) {
                phi_24871_ = true;
            } else {
                phi_24871_ = (0f >= _e742);
            }
            let _e746 = phi_24871_;
            let _e747 = select(_e742, 0f, _e746);
            let _e755 = ((_e747 * _e747) / (((_e747 + 0.4f) * (_e747 + 0.55f)) * (1f + (0.28f * _e747))));
            let _e767 = textureDimensions(global_17, 0u);
            let _e770 = ((_e391.x * 0.0625f) - 0.5f);
            let _e771 = ((_e391.y * 0.0625f) - 0.5f);
            let _e773 = select(0f, _e770, (_e770 > 0f));
            let _e775 = select(0f, _e771, (_e771 > 0f));
            let _e782 = select(0i, select(select(i32(_e773), i32(-2147483648), (_e773 < -2147483600f)), 2147483647i, (_e773 > 2147483500f)), (_e773 == _e773));
            let _e789 = select(0i, select(select(i32(_e775), i32(-2147483648), (_e775 < -2147483600f)), 2147483647i, (_e775 > 2147483500f)), (_e775 == _e775));
            let _e790 = (_e782 + 1i);
            let _e791 = (_e789 + 1i);
            let _e794 = (bitcast<i32>(_e767.x) - 1i);
            let _e795 = (bitcast<i32>(_e767.y) - 1i);
            let _e797 = select(_e794, _e790, (_e790 < _e794));
            let _e799 = select(_e795, _e791, (_e791 < _e795));
            let _e802 = (_e773 - f32(_e782));
            let _e803 = (_e775 - f32(_e789));
            let _e805 = textureLoad(global_17, vec2<i32>(_e782, _e789), 0u);
            let _e807 = textureLoad(global_17, vec2<i32>(_e797, _e789), 0u);
            let _e808 = (1f - _e802);
            let _e825 = textureLoad(global_17, vec2<i32>(_e782, _e799), 0u);
            let _e827 = textureLoad(global_17, vec2<i32>(_e797, _e799), 0u);
            let _e843 = (1f - _e803);
            let _e850 = ((((_e805.x * _e808) + (_e807.x * _e802)) * _e843) + (((_e825.x * _e808) + (_e827.x * _e802)) * _e803));
            let _e851 = ((((_e805.y * _e808) + (_e807.y * _e802)) * _e843) + (((_e825.y * _e808) + (_e827.y * _e802)) * _e803));
            let _e852 = ((((_e805.z * _e808) + (_e807.z * _e802)) * _e843) + (((_e825.z * _e808) + (_e827.z * _e802)) * _e803));
            let _e858 = ((((_e850 * 0.2126f) + (_e851 * 0.7152f)) + (_e852 * 0.0722f)) - 0.4f);
            if (_e858 != _e858) {
                phi_24894_ = true;
            } else {
                phi_24894_ = (0f >= _e858);
            }
            let _e862 = phi_24894_;
            let _e863 = select(_e858, 0f, _e862);
            let _e871 = ((_e863 * _e863) / (((_e863 + 0.4f) * (_e863 + 0.55f)) * (1f + (0.28f * _e863))));
            phi_11355_ = vec3<f32>((((((_e505 * _e526) * 0.012f) + ((_e618 * _e639) * 0.01f)) + ((_e734 * _e755) * 0.008f)) + ((_e850 * _e871) * 0.006f)), ((((((_e506 * _e526) * 0.012f) + ((_e619 * _e639) * 0.01f)) + ((_e735 * _e755) * 0.008f)) + ((_e851 * _e871) * 0.006f)) * 0.94f), ((((((_e507 * _e526) * 0.012f) + ((_e620 * _e639) * 0.01f)) + ((_e736 * _e755) * 0.008f)) + ((_e852 * _e871) * 0.006f)) * 0.84f));
        } else {
            phi_11355_ = vec3<f32>();
        }
        let _e885 = phi_11355_;
        phi_11357_ = _e885;
        phi_11358_ = !(_e419);
    } else {
        phi_11357_ = vec3<f32>();
        phi_11358_ = true;
    }
    let _e888 = phi_11357_;
    let _e890 = phi_11358_;
    let _e892 = select(_e888, vec3<f32>(0f, 0f, 0f), vec3(_e890));
    let _e902 = (_e413 > 0.5f);
    let _e906 = global_1.member.member_3[2u];
    let _e907 = ((_e409.x + _e892.x) * _e906);
    let _e908 = ((_e409.y + _e892.y) * _e906);
    let _e909 = ((_e409.z + _e892.z) * _e906);
    if _e902 {
        if (_e907 != _e907) {
            phi_24938_ = true;
        } else {
            phi_24938_ = (0f >= _e907);
        }
        let _e920 = phi_24938_;
        let _e921 = select(_e907, 0f, _e920);
        if (_e921 != _e921) {
            phi_24953_ = true;
        } else {
            phi_24953_ = (1f <= _e921);
        }
        let _e925 = phi_24953_;
        phi_24913_ = select(_e921, 1f, _e925);
    } else {
        let _e910 = (2.25f * _e907);
        phi_24913_ = ((_e907 * (_e910 + 0.15f)) / ((_e907 * (_e910 + 0.9f)) + 0.6f));
    }
    let _e928 = phi_24913_;
    if (_e928 <= 0.0031308f) {
        phi_24923_ = (12.92f * _e928);
    } else {
        phi_24923_ = ((1.055f * pow(_e928, 0.41666666f)) - 0.055f);
    }
    let _e935 = phi_24923_;
    if _e902 {
        if (_e908 != _e908) {
            phi_24997_ = true;
        } else {
            phi_24997_ = (0f >= _e908);
        }
        let _e946 = phi_24997_;
        let _e947 = select(_e908, 0f, _e946);
        if (_e947 != _e947) {
            phi_25012_ = true;
        } else {
            phi_25012_ = (1f <= _e947);
        }
        let _e951 = phi_25012_;
        phi_24972_ = select(_e947, 1f, _e951);
    } else {
        let _e936 = (2.25f * _e908);
        phi_24972_ = ((_e908 * (_e936 + 0.15f)) / ((_e908 * (_e936 + 0.9f)) + 0.6f));
    }
    let _e954 = phi_24972_;
    if (_e954 <= 0.0031308f) {
        phi_24982_ = (12.92f * _e954);
    } else {
        phi_24982_ = ((1.055f * pow(_e954, 0.41666666f)) - 0.055f);
    }
    let _e961 = phi_24982_;
    if _e902 {
        if (_e909 != _e909) {
            phi_25056_ = true;
        } else {
            phi_25056_ = (0f >= _e909);
        }
        let _e972 = phi_25056_;
        let _e973 = select(_e909, 0f, _e972);
        if (_e973 != _e973) {
            phi_25071_ = true;
        } else {
            phi_25071_ = (1f <= _e973);
        }
        let _e977 = phi_25071_;
        phi_25031_ = select(_e973, 1f, _e977);
    } else {
        let _e962 = (2.25f * _e909);
        phi_25031_ = ((_e909 * (_e962 + 0.15f)) / ((_e909 * (_e962 + 0.9f)) + 0.6f));
    }
    let _e980 = phi_25031_;
    if (_e980 <= 0.0031308f) {
        phi_25041_ = (12.92f * _e980);
    } else {
        phi_25041_ = ((1.055f * pow(_e980, 0.41666666f)) - 0.055f);
    }
    let _e987 = phi_25041_;
    let _e988 = vec3<f32>(_e935, _e961, _e987);
    if _e414 {
        let _e992 = global_1.member.member[0u];
        let _e1000 = (select(0i, select(select(i32(_e992), i32(-2147483648), (_e992 < -2147483600f)), 2147483647i, (_e992 > 2147483500f)), (_e992 == _e992)) - 1i);
        let _e1004 = global_1.member.member[1u];
        let _e1012 = (select(0i, select(select(i32(_e1004), i32(-2147483648), (_e1004 < -2147483600f)), 2147483647i, (_e1004 > 2147483500f)), (_e1004 == _e1004)) - 1i);
        let _e1013 = (_e399 - 1i);
        let _e1014 = (_e407 - 1i);
        let _e1016 = select(0i, _e1013, (_e1013 > 0i));
        let _e1018 = select(0i, _e1014, (_e1014 > 0i));
        let _e1019 = (_e399 + 1i);
        let _e1020 = (_e407 + 1i);
        let _e1022 = select(_e1000, _e1019, (_e1019 < _e1000));
        let _e1024 = select(_e1012, _e1020, (_e1020 < _e1012));
        let _e1026 = textureLoad(global_13, vec2<i32>(_e1016, _e407), 0u);
        let _e1032 = textureLoad(global_13, vec2<i32>(_e1022, _e407), 0u);
        let _e1038 = textureLoad(global_13, vec2<i32>(_e399, _e1018), 0u);
        let _e1044 = textureLoad(global_13, vec2<i32>(_e399, _e1024), 0u);
        let _e1054 = ((((_e409.x * 0.2126f) + (_e409.y * 0.7152f)) + (_e409.z * 0.0722f)) * _e906);
        let _e1057 = sqrt((_e1054 / (_e1054 + 0.4f)));
        let _e1063 = ((((_e1026.x * 0.2126f) + (_e1026.y * 0.7152f)) + (_e1026.z * 0.0722f)) * _e906);
        let _e1066 = sqrt((_e1063 / (_e1063 + 0.4f)));
        let _e1072 = ((((_e1032.x * 0.2126f) + (_e1032.y * 0.7152f)) + (_e1032.z * 0.0722f)) * _e906);
        let _e1075 = sqrt((_e1072 / (_e1072 + 0.4f)));
        let _e1081 = ((((_e1038.x * 0.2126f) + (_e1038.y * 0.7152f)) + (_e1038.z * 0.0722f)) * _e906);
        let _e1084 = sqrt((_e1081 / (_e1081 + 0.4f)));
        let _e1090 = ((((_e1044.x * 0.2126f) + (_e1044.y * 0.7152f)) + (_e1044.z * 0.0722f)) * _e906);
        let _e1093 = sqrt((_e1090 / (_e1090 + 0.4f)));
        let _e1094 = (_e1066 != _e1066);
        if _e1094 {
            phi_25094_ = true;
        } else {
            phi_25094_ = (_e1075 <= _e1066);
        }
        let _e1097 = phi_25094_;
        let _e1098 = select(_e1066, _e1075, _e1097);
        let _e1099 = (_e1057 != _e1057);
        if _e1099 {
            phi_25109_ = true;
        } else {
            phi_25109_ = (_e1098 <= _e1057);
        }
        let _e1102 = phi_25109_;
        let _e1103 = select(_e1057, _e1098, _e1102);
        let _e1104 = (_e1084 != _e1084);
        if _e1104 {
            phi_25124_ = true;
        } else {
            phi_25124_ = (_e1093 <= _e1084);
        }
        let _e1107 = phi_25124_;
        let _e1108 = select(_e1084, _e1093, _e1107);
        if (_e1103 != _e1103) {
            phi_25139_ = true;
        } else {
            phi_25139_ = (_e1108 <= _e1103);
        }
        let _e1112 = phi_25139_;
        let _e1113 = select(_e1103, _e1108, _e1112);
        if _e1094 {
            phi_25154_ = true;
        } else {
            phi_25154_ = (_e1075 >= _e1066);
        }
        let _e1116 = phi_25154_;
        let _e1117 = select(_e1066, _e1075, _e1116);
        if _e1099 {
            phi_25169_ = true;
        } else {
            phi_25169_ = (_e1117 >= _e1057);
        }
        let _e1120 = phi_25169_;
        let _e1121 = select(_e1057, _e1117, _e1120);
        if _e1104 {
            phi_25184_ = true;
        } else {
            phi_25184_ = (_e1093 >= _e1084);
        }
        let _e1124 = phi_25184_;
        let _e1125 = select(_e1084, _e1093, _e1124);
        if (_e1121 != _e1121) {
            phi_25199_ = true;
        } else {
            phi_25199_ = (_e1125 >= _e1121);
        }
        let _e1129 = phi_25199_;
        let _e1130 = select(_e1121, _e1125, _e1129);
        let _e1131 = (_e1130 - _e1113);
        let _e1132 = (_e1075 - _e1066);
        let _e1133 = (_e1093 - _e1084);
        let _e1134 = abs(_e1132);
        let _e1135 = abs(_e1133);
        if (_e1134 != _e1134) {
            phi_25214_ = true;
        } else {
            phi_25214_ = (_e1135 >= _e1134);
        }
        let _e1139 = phi_25214_;
        let _e1142 = (0.045f + (0.085f * _e1130));
        let _e1143 = (0.5f * _e1131);
        if (_e1142 != _e1142) {
            phi_25229_ = true;
        } else {
            phi_25229_ = (_e1143 >= _e1142);
        }
        let _e1147 = phi_25229_;
        if (select(_e1134, _e1135, _e1139) < select(_e1142, _e1143, _e1147)) {
            phi_11704_ = vec3<f32>();
            phi_11705_ = true;
        } else {
            let _e1151 = textureLoad(global_13, vec2<i32>(_e1016, _e1018), 0u);
            let _e1160 = ((((_e1151.x * 0.2126f) + (_e1151.y * 0.7152f)) + (_e1151.z * 0.0722f)) * _e906);
            let _e1163 = sqrt((_e1160 / (_e1160 + 0.4f)));
            let _e1165 = textureLoad(global_13, vec2<i32>(_e1022, _e1018), 0u);
            let _e1174 = ((((_e1165.x * 0.2126f) + (_e1165.y * 0.7152f)) + (_e1165.z * 0.0722f)) * _e906);
            let _e1177 = sqrt((_e1174 / (_e1174 + 0.4f)));
            let _e1179 = textureLoad(global_13, vec2<i32>(_e1016, _e1024), 0u);
            let _e1188 = ((((_e1179.x * 0.2126f) + (_e1179.y * 0.7152f)) + (_e1179.z * 0.0722f)) * _e906);
            let _e1191 = sqrt((_e1188 / (_e1188 + 0.4f)));
            let _e1193 = textureLoad(global_13, vec2<i32>(_e1022, _e1024), 0u);
            let _e1202 = ((((_e1193.x * 0.2126f) + (_e1193.y * 0.7152f)) + (_e1193.z * 0.0722f)) * _e906);
            let _e1205 = sqrt((_e1202 / (_e1202 + 0.4f)));
            let _e1210 = (((2f * _e1132) + (_e1177 - _e1163)) + (_e1205 - _e1191));
            let _e1215 = (((2f * _e1133) + (_e1191 - _e1163)) + (_e1205 - _e1177));
            let _e1216 = abs(_e1210);
            let _e1217 = abs(_e1215);
            let _e1218 = (_e1216 != _e1216);
            if _e1218 {
                phi_25252_ = true;
            } else {
                phi_25252_ = (_e1217 >= _e1216);
            }
            let _e1221 = phi_25252_;
            let _e1222 = select(_e1216, _e1217, _e1221);
            if _e1218 {
                phi_25267_ = true;
            } else {
                phi_25267_ = (_e1217 <= _e1216);
            }
            let _e1225 = phi_25267_;
            let _e1226 = select(_e1216, _e1217, _e1225);
            if (_e1222 <= (2f * _e1131)) {
                phi_11699_ = vec3<f32>();
                phi_11700_ = true;
            } else {
                let _e1229 = (_e1226 == 0f);
                if _e1229 {
                    phi_11698_ = vec3<f32>();
                } else {
                    let _e1233 = ((((2f * _e1057) - _e1113) - _e1130) / _e1131);
                    if (_e1216 > _e1217) {
                        phi_11653_ = select(vec3<f32>(_e1032.x, _e1032.y, _e1032.z), vec3<f32>(_e1026.x, _e1026.y, _e1026.z), vec3(((_e1210 * _e1233) > 0f)));
                    } else {
                        phi_11653_ = select(vec3<f32>(_e1044.x, _e1044.y, _e1044.z), vec3<f32>(_e1038.x, _e1038.y, _e1038.z), vec3(((_e1215 * _e1233) > 0f)));
                    }
                    let _e1244 = phi_11653_;
                    let _e1246 = ((_e1222 / _e1131) - 2f);
                    if (_e1246 != _e1246) {
                        phi_25282_ = true;
                    } else {
                        phi_25282_ = (1f <= _e1246);
                    }
                    let _e1250 = phi_25282_;
                    let _e1259 = ((((0.22f * (_e1226 / _e1222)) * select(_e1246, 1f, _e1250)) * abs(_e1233)) / sqrt(_e409.w));
                    let _e1266 = ((_e1244.x + _e892.x) * _e906);
                    let _e1267 = ((_e1244.y + _e892.y) * _e906);
                    let _e1268 = ((_e1244.z + _e892.z) * _e906);
                    if _e902 {
                        if (_e1266 != _e1266) {
                            phi_25326_ = true;
                        } else {
                            phi_25326_ = (0f >= _e1266);
                        }
                        let _e1279 = phi_25326_;
                        let _e1280 = select(_e1266, 0f, _e1279);
                        if (_e1280 != _e1280) {
                            phi_25341_ = true;
                        } else {
                            phi_25341_ = (1f <= _e1280);
                        }
                        let _e1284 = phi_25341_;
                        phi_25301_ = select(_e1280, 1f, _e1284);
                    } else {
                        let _e1269 = (2.25f * _e1266);
                        phi_25301_ = ((_e1266 * (_e1269 + 0.15f)) / ((_e1266 * (_e1269 + 0.9f)) + 0.6f));
                    }
                    let _e1287 = phi_25301_;
                    if (_e1287 <= 0.0031308f) {
                        phi_25311_ = (12.92f * _e1287);
                    } else {
                        phi_25311_ = ((1.055f * pow(_e1287, 0.41666666f)) - 0.055f);
                    }
                    let _e1294 = phi_25311_;
                    if _e902 {
                        if (_e1267 != _e1267) {
                            phi_25385_ = true;
                        } else {
                            phi_25385_ = (0f >= _e1267);
                        }
                        let _e1305 = phi_25385_;
                        let _e1306 = select(_e1267, 0f, _e1305);
                        if (_e1306 != _e1306) {
                            phi_25400_ = true;
                        } else {
                            phi_25400_ = (1f <= _e1306);
                        }
                        let _e1310 = phi_25400_;
                        phi_25360_ = select(_e1306, 1f, _e1310);
                    } else {
                        let _e1295 = (2.25f * _e1267);
                        phi_25360_ = ((_e1267 * (_e1295 + 0.15f)) / ((_e1267 * (_e1295 + 0.9f)) + 0.6f));
                    }
                    let _e1313 = phi_25360_;
                    if (_e1313 <= 0.0031308f) {
                        phi_25370_ = (12.92f * _e1313);
                    } else {
                        phi_25370_ = ((1.055f * pow(_e1313, 0.41666666f)) - 0.055f);
                    }
                    let _e1320 = phi_25370_;
                    if _e902 {
                        if (_e1268 != _e1268) {
                            phi_25444_ = true;
                        } else {
                            phi_25444_ = (0f >= _e1268);
                        }
                        let _e1331 = phi_25444_;
                        let _e1332 = select(_e1268, 0f, _e1331);
                        if (_e1332 != _e1332) {
                            phi_25459_ = true;
                        } else {
                            phi_25459_ = (1f <= _e1332);
                        }
                        let _e1336 = phi_25459_;
                        phi_25419_ = select(_e1332, 1f, _e1336);
                    } else {
                        let _e1321 = (2.25f * _e1268);
                        phi_25419_ = ((_e1268 * (_e1321 + 0.15f)) / ((_e1268 * (_e1321 + 0.9f)) + 0.6f));
                    }
                    let _e1339 = phi_25419_;
                    if (_e1339 <= 0.0031308f) {
                        phi_25429_ = (12.92f * _e1339);
                    } else {
                        phi_25429_ = ((1.055f * pow(_e1339, 0.41666666f)) - 0.055f);
                    }
                    let _e1346 = phi_25429_;
                    let _e1347 = (1f - _e1259);
                    phi_11698_ = vec3<f32>(((_e935 * _e1347) + (_e1294 * _e1259)), ((_e961 * _e1347) + (_e1320 * _e1259)), ((_e987 * _e1347) + (_e1346 * _e1259)));
                }
                let _e1359 = phi_11698_;
                phi_11699_ = _e1359;
                phi_11700_ = _e1229;
            }
            let _e1361 = phi_11699_;
            let _e1363 = phi_11700_;
            phi_11704_ = _e1361;
            phi_11705_ = _e1363;
        }
        let _e1365 = phi_11704_;
        let _e1367 = phi_11705_;
        phi_11710_ = select(_e1365, _e988, vec3(_e1367));
    } else {
        phi_11710_ = _e988;
    }
    let _e1371 = phi_11710_;
    global_18 = vec4<f32>(_e1371.x, _e1371.y, _e1371.z, 1f);
    return;
}

@fragment 
fn accumulate(@builtin(position) param: vec4<f32>) -> @location(0) vec4<f32> {
    global = param;
    function_5();
    let _e3 = global_6;
    return _e3;
}

@fragment 
fn map_software(@builtin(position) param_1: vec4<f32>) -> FragmentOutput {
    global = param_1;
    function_7();
    let _e4 = global_7;
    let _e5 = global_8;
    return FragmentOutput(_e4, _e5);
}

@fragment 
fn map(@builtin(position) param_2: vec4<f32>) -> FragmentOutput {
    global = param_2;
    function_9();
    let _e4 = global_7;
    let _e5 = global_8;
    return FragmentOutput(_e4, _e5);
}

@fragment 
fn shade(@builtin(position) param_3: vec4<f32>) -> @location(0) vec4<f32> {
    global = param_3;
    function_10();
    let _e3 = global_6;
    return _e3;
}

@fragment 
fn reduce(@builtin(position) param_4: vec4<f32>) -> @location(0) vec4<f32> {
    global = param_4;
    function_11();
    let _e3 = global_10;
    return _e3;
}

@vertex 
fn vertex(@builtin(vertex_index) param_5: u32) -> @builtin(position) vec4<f32> {
    global_11 = param_5;
    function_12();
    let _e3 = global_12;
    return _e3;
}

@fragment 
fn resolve(@builtin(position) param_6: vec4<f32>) -> @location(0) vec4<f32> {
    global = param_6;
    function_13();
    let _e3 = global_18;
    return _e3;
}
