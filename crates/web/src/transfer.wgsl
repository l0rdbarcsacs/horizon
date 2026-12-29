struct type_6 {
    member: vec4<f32>,
    member_1: vec4<f32>,
    member_2: vec4<f32>,
    member_3: vec4<f32>,
    member_4: vec4<f32>,
    member_5: vec4<f32>,
    member_6: array<vec4<f32>, 6>,
}

struct type_7 {
    member: type_6,
}

struct type_15 {
    member: vec4<f32>,
    member_1: vec4<f32>,
}

var<private> global: vec3<u32>;
@group(0) @binding(0) 
var<uniform> global_1: type_7;
@group(0) @binding(1) 
var global_2: texture_storage_2d<rgba32float,write>;
@group(0) @binding(2) 
var global_3: texture_storage_2d<rgba32float,write>;

fn function_(param_2: f32, param_3: f32) -> f32 {
    let _e217 = (param_2 + 17f);
    let _e218 = (_e217 * 0.1031f);
    let _e220 = (_e218 - floor(_e218));
    let _e222 = ((param_3 + 43f) * 0.103f);
    let _e224 = (_e222 - floor(_e222));
    let _e225 = (_e217 * 0.0973f);
    let _e227 = (_e225 - floor(_e225));
    let _e235 = (((_e220 * (_e224 + 33.33f)) + (_e224 * (_e227 + 33.33f))) + (_e227 * (_e220 + 33.33f)));
    let _e240 = (((_e220 + _e224) + (2f * _e235)) * (_e227 + _e235));
    return (_e240 - floor(_e240));
}

fn function_1(param_4: f32, param_5: f32, param_6: f32) -> f32 {
    let _e218 = floor(param_4);
    let _e219 = floor(param_5);
    let _e220 = (_e219 + 1f);
    let _e222 = select(_e220, 0f, (_e220 == param_6));
    let _e223 = (param_4 - _e218);
    let _e227 = ((_e223 * _e223) * (3f - (2f * _e223)));
    let _e228 = (param_5 - _e219);
    let _e233 = function_(_e218, _e219);
    let _e234 = (1f - _e227);
    let _e236 = (_e218 + 1f);
    let _e237 = function_(_e236, _e219);
    let _e239 = ((_e233 * _e234) + (_e237 * _e227));
    let _e240 = function_(_e218, _e222);
    let _e242 = function_(_e236, _e222);
    return (_e239 + ((((_e240 * _e234) + (_e242 * _e227)) - _e239) * ((_e228 * _e228) * (3f - (2f * _e228)))));
}

fn function_2(param_7: f32, param_8: f32, param_9: f32, param_10: f32, param_11: f32) -> f32 {
    var phi_6348_: bool;
    var phi_6363_: bool;
    var phi_2964_: f32;

    let _e221 = (1.48f - (param_11 * param_9));
    if (_e221 != _e221) {
        phi_6348_ = true;
    } else {
        phi_6348_ = (0f >= _e221);
    }
    let _e225 = phi_6348_;
    let _e226 = select(_e221, 0f, _e225);
    if (_e226 != _e226) {
        phi_6363_ = true;
    } else {
        phi_6363_ = (1f <= _e226);
    }
    let _e230 = phi_6363_;
    let _e231 = select(_e226, 1f, _e230);
    let _e235 = ((_e231 * _e231) * (3f - (2f * _e231)));
    if (_e235 <= 0f) {
        phi_2964_ = 0f;
    } else {
        let _e242 = function_1(((param_7 * param_9) + param_10), ((param_8 - floor(param_8)) * param_10), param_10);
        phi_2964_ = (_e235 * (_e242 - 0.5f));
    }
    let _e246 = phi_2964_;
    return _e246;
}

fn function_3(param_12: f32, param_13: f32, param_14: f32, param_15: f32, param_16: f32) -> f32 {
    var phi_6260_: bool;
    var phi_6304_: bool;
    var phi_6319_: bool;
    var phi_6289_: f32;
    var phi_3159_: f32;
    var phi_3169_: f32;

    let _e223 = ((param_13 - (param_14 * 0.15915494f)) + (0.13f * param_12));
    let _e227 = (param_15 * (1f + (0.12f * abs(param_14))));
    let _e228 = function_2(param_12, _e223, 5.7f, 17f, _e227);
    let _e232 = ((_e223 + (0.013f * _e228)) + (0.004f * param_14));
    let _e235 = function_2((param_12 + (0.055f * _e228)), _e232, 12.9f, 43f, _e227);
    let _e238 = ((param_12 + (0.063f * _e228)) * 7.5f);
    let _e241 = ((_e232 - floor(_e232)) * 24f);
    let _e242 = floor(_e238);
    let _e244 = floor(_e241);
    let _e245 = function_((_e242 + 37f), _e244);
    let _e246 = (_e245 - 0.5f);
    let _e250 = (((_e238 - _e242) - 0.5f) + (0.14f * _e246));
    let _e254 = (((_e241 - _e244) - 0.5f) - (0.12f * _e246));
    let _e259 = (1f - (5.6f * ((_e250 * _e250) + (_e254 * _e254))));
    if (_e259 != _e259) {
        phi_6260_ = true;
    } else {
        phi_6260_ = (0f >= _e259);
    }
    let _e263 = phi_6260_;
    let _e264 = select(_e259, 0f, _e263);
    let _e267 = (((3.7f * _e246) * _e264) * _e264);
    let _e277 = ((2f * _e267) / (1f + (_e267 * _e267)));
    let _e284 = (((param_12 + (0.082f * _e228)) + (0.034f * _e235)) + (((_e254 + (_e267 * _e250)) * -0.13333334f) * _e277));
    let _e287 = ((_e223 + (0.012f * _e235)) + (((_e250 - (_e267 * _e254)) * 0.041666668f) * _e277));
    let _e288 = function_2(_e284, _e287, 24.7f, 68f, _e227);
    let _e290 = (_e284 + (0.018f * _e288));
    let _e292 = (_e287 + (0.005f * _e288));
    let _e293 = function_2(_e290, _e292, 52.3f, 91f, _e227);
    let _e298 = function_2((_e290 + (0.009f * _e293)), (_e292 - (0.003f * param_14)), 46f, 218f, _e227);
    let _e302 = ((_e290 + (0.007f * _e298)) + (0.006f * _e293));
    let _e304 = (1.42f - (_e227 * 84f));
    if (_e304 != _e304) {
        phi_6304_ = true;
    } else {
        phi_6304_ = (0f >= _e304);
    }
    let _e308 = phi_6304_;
    let _e309 = select(_e304, 0f, _e308);
    if (_e309 != _e309) {
        phi_6319_ = true;
    } else {
        phi_6319_ = (1f <= _e309);
    }
    let _e313 = phi_6319_;
    let _e314 = select(_e309, 1f, _e313);
    let _e318 = ((_e314 * _e314) * (3f - (2f * _e314)));
    if (_e318 <= 0f) {
        phi_6289_ = 0f;
    } else {
        let _e325 = function_1(((_e302 * 48f) + 83f), ((_e292 - floor(_e292)) * 117f), 117f);
        let _e326 = (_e325 - 0.56f);
        phi_6289_ = (_e318 * ((1f / (1f + (((38f + (116f * _e318)) * _e326) * _e326))) - 0.36f));
    }
    let _e336 = phi_6289_;
    let _e337 = function_2(_e302, _e292, 106f, 163f, _e227);
    let _e340 = ((0.68f * _e336) + (0.73f * _e337));
    if (param_16 > 0.5f) {
        let _e344 = function_2((_e302 + (0.004f * _e337)), _e292, 192f, 279f, _e227);
        phi_3159_ = (_e340 + (0.59f * _e344));
    } else {
        phi_3159_ = _e340;
    }
    let _e348 = phi_3159_;
    if (param_16 > 1.5f) {
        let _e352 = function_2(_e302, (_e292 + (0.002f * _e298)), 378f, 421f, _e227);
        phi_3169_ = (_e348 + (0.4f * _e352));
    } else {
        phi_3169_ = _e348;
    }
    let _e356 = phi_3169_;
    return ((((((0.74f * _e228) + (0.69f * _e235)) + (0.68f * _e288)) + (0.78f * _e293)) + (0.67f * _e298)) + ((1f + (0.65f * _e298)) * _e356));
}

fn function_4(param_17: f32) -> vec3<f32> {
    var phi_6191_: bool;

    if (param_17 != param_17) {
        phi_6191_ = true;
    } else {
        phi_6191_ = (0.1f >= param_17);
    }
    let _e219 = phi_6191_;
    let _e220 = select(param_17, 0.1f, _e219);
    let _e223 = (exp2((5.799634f / _e220)) - 1f);
    let _e227 = (exp2((7.9348226f / _e220)) - 1f);
    return vec3<f32>((55f / _e223), ((7.1499996f / _e223) + (103.53f / _e227)), (((2.75f / _e223) + (19.039999f / _e227)) + (249.1f / (exp2((10.459538f / _e220)) - 1f))));
}

fn function_5(param_18: f32, param_19: f32, param_20: f32, param_21: f32, param_22: f32) -> vec2<f32> {
    let _e223 = ((param_19 - (param_21 * 0.15915494f)) + (0.105f * param_18));
    let _e227 = (param_22 * (1f + (0.14f * abs(param_21))));
    let _e230 = function_2((param_18 + (0.023f * param_20)), _e223, 5.3f, 12f, _e227);
    let _e234 = ((_e223 + (0.014f * _e230)) + (0.008f * param_20));
    let _e237 = function_2((param_18 + (0.072f * _e230)), _e234, 13.8f, 26f, _e227);
    let _e248 = function_2((((param_18 + (0.09f * _e230)) + (0.036f * _e237)) + (param_20 * (0.012f + (0.021f * _e230)))), (_e234 + (0.008f * _e237)), 33.5f, 45f, _e227);
    return vec2<f32>((((1.28f * _e230) + (0.93f * _e237)) + (0.67f * _e248)), ((0.71f * _e237) + (1.24f * _e248)));
}

fn function_6(param_23: f32, param_24: f32, param_25: f32) -> vec2<f32> {
    let _e218 = (param_25 * param_25);
    let _e221 = sqrt((_e218 + (param_23 * param_23)));
    let _e224 = sqrt((_e218 + (param_24 * param_24)));
    let _e226 = (_e221 + _e224);
    let _e227 = ((param_23 + param_24) / _e226);
    let _e233 = (((0.5f * (1f - (_e227 * _e227))) * _e226) / (_e221 * _e224));
    let _e234 = (_e218 + 16f);
    let _e237 = (_e218 / (_e234 * sqrt(_e234)));
    return vec2<f32>((_e233 - _e237), (((_e233 * _e221) / _e226) - (0.5f * _e237)));
}

fn function_7() {
    var phi_5206_: bool;
    var phi_499_: u32;
    var phi_500_: f32;
    var phi_501_: f32;
    var phi_534_: bool;
    var phi_546_: bool;
    var phi_548_: vec2<f32>;
    var phi_551_: vec4<f32>;
    var phi_553_: u32;
    var phi_555_: vec4<f32>;
    var phi_557_: vec4<f32>;
    var phi_605_: bool;
    var phi_606_: bool;
    var phi_607_: bool;
    var phi_623_: bool;
    var phi_624_: bool;
    var phi_5221_: bool;
    var phi_648_: bool;
    var phi_5236_: bool;
    var phi_654_: f32;
    var phi_655_: f32;
    var phi_5251_: bool;
    var phi_5266_: bool;
    var phi_820_: bool;
    var phi_833_: bool;
    var phi_834_: bool;
    var phi_5281_: bool;
    var phi_1053_: vec4<f32>;
    var phi_1054_: vec4<f32>;
    var phi_1055_: bool;
    var phi_1056_: vec4<f32>;
    var phi_1057_: vec4<f32>;
    var phi_1058_: bool;
    var phi_1062_: vec4<f32>;
    var phi_1063_: vec4<f32>;
    var phi_1064_: bool;
    var phi_1065_: vec4<f32>;
    var phi_1066_: vec4<f32>;
    var phi_1067_: bool;
    var phi_1076_: bool;
    var phi_5296_: bool;
    var phi_5311_: bool;
    var phi_1094_: bool;
    var phi_1096_: bool;
    var phi_1097_: bool;
    var phi_1098_: bool;
    var phi_1099_: bool;
    var phi_1120_: bool;
    var phi_1121_: bool;
    var phi_1122_: bool;
    var phi_1123_: bool;
    var phi_1190_: vec4<f32>;
    var phi_1191_: f32;
    var phi_5326_: bool;
    var phi_5341_: bool;
    var phi_5356_: bool;
    var phi_5371_: bool;
    var phi_5386_: bool;
    var phi_5401_: bool;
    var phi_5416_: bool;
    var phi_5431_: bool;
    var phi_5446_: bool;
    var phi_1410_: vec2<f32>;
    var phi_5461_: bool;
    var phi_5476_: bool;
    var phi_5491_: bool;
    var phi_5506_: bool;
    var phi_1429_: vec2<f32>;
    var phi_5521_: bool;
    var phi_5536_: bool;
    var phi_5566_: bool;
    var phi_1679_: vec4<f32>;
    var phi_1680_: vec4<f32>;
    var phi_5551_: bool;
    var phi_1579_: vec4<f32>;
    var phi_1681_: vec4<f32>;
    var phi_5581_: bool;
    var phi_5596_: bool;
    var phi_5611_: bool;
    var phi_5626_: bool;
    var phi_5641_: bool;
    var phi_5656_: bool;
    var phi_1720_: vec2<f32>;
    var phi_5677_: bool;
    var phi_5698_: bool;
    var phi_1975_: vec2<f32>;
    var phi_1998_: vec2<f32>;
    var phi_5740_: bool;
    var phi_5755_: bool;
    var phi_2070_: bool;
    var phi_2083_: bool;
    var phi_2110_: vec4<f32>;
    var phi_2112_: vec4<f32>;
    var phi_2113_: bool;
    var phi_5770_: bool;
    var phi_5794_: bool;
    var phi_5809_: bool;
    var phi_5828_: bool;
    var phi_5843_: bool;
    var phi_2329_: f32;
    var phi_2347_: f32;
    var phi_5876_: bool;
    var phi_5891_: bool;
    var phi_2413_: vec4<f32>;
    var phi_2414_: vec4<f32>;
    var phi_2440_: vec4<f32>;
    var phi_2441_: vec4<f32>;
    var phi_2442_: vec4<f32>;
    var phi_2443_: bool;
    var phi_2444_: vec4<f32>;
    var phi_2445_: bool;
    var phi_2446_: bool;
    var phi_2454_: vec4<f32>;
    var phi_2455_: bool;
    var phi_2459_: vec4<f32>;
    var phi_2460_: bool;
    var phi_2461_: vec4<f32>;
    var phi_2462_: bool;
    var phi_2463_: bool;
    var phi_2471_: vec4<f32>;
    var phi_2472_: bool;
    var phi_2476_: vec4<f32>;
    var phi_2477_: bool;
    var phi_2478_: vec4<f32>;
    var phi_2479_: bool;
    var phi_2480_: bool;
    var phi_2481_: vec4<f32>;
    var phi_2482_: bool;
    var phi_2483_: bool;
    var phi_2484_: vec4<f32>;
    var phi_2485_: bool;
    var phi_2486_: bool;
    var phi_2487_: vec4<f32>;
    var phi_2488_: bool;
    var phi_2489_: bool;
    var phi_2490_: vec4<f32>;
    var phi_2491_: bool;
    var phi_2492_: bool;
    var phi_2501_: vec4<f32>;
    var phi_2511_: vec2<f32>;
    var phi_2512_: vec2<f32>;
    var phi_2513_: vec4<f32>;
    var phi_2535_: vec4<f32>;
    var phi_2536_: u32;
    var phi_2538_: vec4<f32>;
    var phi_2539_: u32;
    var phi_2540_: bool;
    var phi_2541_: bool;
    var phi_2542_: vec4<f32>;
    var phi_2543_: vec2<f32>;
    var phi_2546_: vec4<f32>;
    var phi_2547_: u32;
    var phi_2549_: bool;
    var phi_2550_: bool;
    var phi_2551_: bool;
    var phi_2553_: vec4<f32>;
    var phi_2554_: f32;
    var phi_2555_: f32;
    var phi_2556_: f32;
    var phi_2557_: f32;
    var phi_2558_: f32;
    var phi_2559_: f32;
    var phi_2560_: f32;
    var phi_2561_: f32;
    var phi_2562_: f32;
    var phi_2563_: f32;
    var phi_2564_: f32;
    var phi_2565_: f32;
    var phi_2566_: f32;
    var phi_2567_: f32;
    var phi_2568_: vec2<f32>;
    var phi_2571_: vec4<f32>;
    var phi_2572_: u32;
    var phi_2574_: vec4<f32>;
    var phi_2575_: vec4<f32>;
    var phi_2576_: bool;
    var phi_2577_: bool;
    var phi_2578_: bool;
    var phi_2579_: bool;
    var phi_2581_: vec4<f32>;
    var phi_2582_: f32;
    var phi_2583_: f32;
    var phi_2584_: f32;
    var phi_2585_: f32;
    var phi_2586_: f32;
    var phi_2587_: f32;
    var phi_2588_: f32;
    var phi_2589_: f32;
    var phi_2590_: f32;
    var phi_2591_: f32;
    var phi_2592_: f32;
    var phi_2593_: f32;
    var phi_2594_: f32;
    var phi_2595_: f32;
    var phi_2596_: vec2<f32>;
    var phi_552_: vec4<f32>;
    var phi_554_: u32;
    var phi_558_: vec4<f32>;
    var phi_2598_: vec4<f32>;
    var phi_2599_: bool;
    var phi_2600_: bool;
    var phi_2601_: bool;
    var phi_2603_: bool;
    var phi_2604_: bool;
    var phi_6406_: bool;
    var phi_5166_: bool;
    var phi_5165_: bool;
    var phi_5164_: bool;
    var phi_5163_: bool;
    var phi_5162_: bool;
    var phi_5160_: vec4<f32>;
    var phi_5159_: vec4<f32>;
    var phi_5158_: vec2<f32>;
    var phi_5156_: f32;
    var phi_5155_: f32;
    var phi_5154_: f32;
    var phi_5153_: f32;
    var phi_5152_: f32;
    var phi_5151_: f32;
    var phi_5150_: f32;
    var phi_5149_: f32;
    var phi_5148_: f32;
    var phi_5147_: f32;
    var phi_5146_: f32;
    var phi_5145_: f32;
    var phi_5144_: f32;
    var phi_5143_: f32;
    var phi_2609_: type_15;
    var local: vec4<f32>;
    var local_1: vec4<f32>;
    var local_2: vec4<f32>;
    var local_3: vec4<f32>;
    var phi_2764_: type_15;
    var local_4: vec4<f32>;
    var phi_2780_: type_15;
    var local_5: vec4<f32>;
    var phi_2788_: type_15;
    var local_6: vec4<f32>;
    var phi_2799_: type_15;
    var phi_2804_: type_15;

    switch bitcast<i32>(0u) {
        default: {
            let _e216 = global;
            let _e218 = f32(_e216.x);
            let _e220 = f32(_e216.y);
            let _e224 = global_1.member.member[0u];
            if (_e218 >= _e224) {
            } else {
                let _e229 = global_1.member.member[1u];
                if (_e220 >= _e229) {
                } else {
                    let _e236 = global_1.member.member_4[2u];
                    let _e241 = global_1.member.member_4[3u];
                    let _e247 = (((2f * ((_e218 + 0.5f) + _e236)) - _e224) / _e229);
                    let _e248 = ((_e229 - (2f * ((_e220 + 0.5f) + _e241))) / _e229);
                    let _e252 = global_1.member.member_1[0u];
                    let _e256 = global_1.member.member_1[1u];
                    let _e260 = global_1.member.member_1[2u];
                    let _e261 = sin(_e260);
                    let _e262 = cos(_e260);
                    let _e265 = select(_e262, 0f, (abs(_e262) < 0.0000001f));
                    let _e266 = (_e252 * _e252);
                    let _e267 = (1f - _e266);
                    if (_e267 != _e267) {
                        phi_5206_ = true;
                    } else {
                        phi_5206_ = (0f >= _e267);
                    }
                    let _e271 = phi_5206_;
                    let _e273 = sqrt(select(_e267, 0f, _e271));
                    let _e274 = (1f + _e273);
                    let _e275 = (1f - _e273);
                    let _e278 = ((_e256 - _e274) * (_e256 - _e275));
                    let _e279 = (_e256 * _e256);
                    let _e282 = (_e279 + ((_e266 * _e265) * _e265));
                    let _e283 = (_e279 + _e266);
                    let _e288 = ((_e283 * _e283) - (((_e266 * _e278) * _e261) * _e261));
                    let _e292 = global_1.member.member_5[0u];
                    let _e297 = global_1.member.member_5[1u];
                    let _e303 = global_1.member.member[2u];
                    let _e304 = (((_e247 * _e292) - (_e248 * _e297)) * _e303);
                    let _e308 = (((_e247 * _e297) + (_e248 * _e292)) * _e303);
                    let _e314 = (1f / sqrt(((1f + (_e304 * _e304)) + (_e308 * _e308))));
                    let _e318 = global_1.member.member_2[1u];
                    let _e319 = cos(_e318);
                    let _e320 = sin(_e318);
                    let _e324 = global_1.member.member_2[0u];
                    let _e325 = cos(_e324);
                    let _e326 = sin(_e324);
                    let _e328 = (_e319 - (_e308 * _e320));
                    let _e332 = (((_e304 * _e326) - (_e328 * _e325)) * _e314);
                    let _e340 = (((_e304 * _e325) + (_e328 * _e326)) * _e314);
                    let _e344 = global_1.member.member_2[2u];
                    let _e348 = global_1.member.member_2[3u];
                    let _e354 = (1f / sqrt(((1f - (_e344 * _e344)) - (_e348 * _e348))));
                    let _e357 = ((_e348 * _e332) + (_e344 * _e340));
                    let _e362 = (_e354 * (1f - ((_e354 * _e357) / (_e354 + 1f))));
                    let _e367 = (-((-((_e320 + (_e308 * _e319))) * _e314)) * sqrt(_e282));
                    let _e372 = (((_e362 * _e344) - _e340) * sqrt((_e288 / _e282)));
                    let _e373 = (_e261 * _e372);
                    let _e374 = (_e278 * _e282);
                    let _e380 = (2f * _e252);
                    let _e384 = (((sqrt((_e374 / _e288)) * _e354) * (1f - _e357)) + (((_e380 * _e256) * _e373) / _e288));
                    let _e385 = (_e252 * _e384);
                    let _e386 = (_e367 * _e367);
                    let _e389 = (_e385 * _e385);
                    let _e392 = (_e386 + ((_e265 * _e265) * ((_e372 * _e372) - _e389)));
                    let _e394 = (_e372 - (_e385 * _e261));
                    let _e396 = (_e392 + (_e373 * _e373));
                    let _e399 = (3f * (_e386 + (_e394 * _e394)));
                    let _e401 = ((2f * _e266) * _e392);
                    let _e415 = global_1.member.member_4[1u];
                    if (_e415 < 0.5f) {
                        phi_499_ = 96u;
                        phi_500_ = 0.48f;
                        phi_501_ = 0.3f;
                    } else {
                        let _e417 = (_e415 < 1.5f);
                        phi_499_ = select(320u, 160u, _e417);
                        phi_500_ = select(0.17f, 0.32f, _e417);
                        phi_501_ = select(0.1f, 0.19f, _e417);
                    }
                    let _e422 = phi_499_;
                    let _e424 = phi_500_;
                    let _e426 = phi_501_;
                    let _e427 = (2f * _e389);
                    let _e432 = (_e426 / sqrt(((_e396 + _e427) + (_e384 * _e384))));
                    let _e433 = (1f / _e274);
                    let _e437 = global_1.member.member_3[0u];
                    let _e438 = (1f / _e437);
                    let _e442 = global_1.member.member_3[1u];
                    let _e443 = (1f / _e442);
                    let _e444 = (_e389 - _e396);
                    let _e449 = (_e433 * (_e444 + (_e433 * (_e399 - (_e401 * _e433)))));
                    let _e453 = global_1.member.member_3[3u];
                    if (_e453 > 0.5f) {
                        phi_534_ = (_e453 < 2.5f);
                    } else {
                        phi_534_ = false;
                    }
                    let _e457 = phi_534_;
                    if (_e453 > 2.5f) {
                        let _e462 = global_1.member.member_5[2u];
                        phi_546_ = (_e462 > 0f);
                    } else {
                        phi_546_ = false;
                    }
                    let _e465 = phi_546_;
                    phi_548_ = vec2<f32>(0f, 0f);
                    phi_551_ = vec4<f32>(((((_e362 * _e348) - _e332) * sqrt(_e374)) / _e279), (-(_e265) * _e367), -(_e372), (_e261 * _e367));
                    phi_553_ = 0u;
                    phi_555_ = vec4<f32>(0f, 0f, 0f, 0f);
                    phi_557_ = vec4<f32>((1f / _e256), _e261, 0f, _e265);
                    loop {
                        let _e467 = phi_548_;
                        let _e469 = phi_551_;
                        let _e471 = phi_553_;
                        let _e473 = phi_555_;
                        let _e475 = phi_557_;
                        local = _e475;
                        local_1 = _e475;
                        local_2 = _e475;
                        local_3 = _e475;
                        local_4 = _e473;
                        local_5 = _e473;
                        local_6 = _e473;
                        let _e476 = (_e471 < _e422);
                        if _e476 {
                            let _e477 = -(_e396);
                            let _e481 = (_e477 - ((_e427 * _e475.w) * _e475.w));
                            let _e487 = (_e475.x * (_e444 + (_e475.x * (_e399 - (_e401 * _e475.x)))));
                            let _e489 = (_e481 * _e475.y);
                            let _e491 = (_e481 * _e475.z);
                            let _e493 = ((_e481 + _e389) * _e475.w);
                            if (_e475.x >= _e438) {
                                if (_e469.x >= 0f) {
                                    if (_e487 >= 0f) {
                                        phi_605_ = (_e449 < 0f);
                                    } else {
                                        phi_605_ = true;
                                    }
                                    let _e501 = phi_605_;
                                    phi_606_ = _e501;
                                } else {
                                    phi_606_ = true;
                                }
                                let _e503 = phi_606_;
                                phi_607_ = _e503;
                            } else {
                                phi_607_ = true;
                            }
                            let _e505 = phi_607_;
                            if _e505 {
                                if _e457 {
                                    if (_e473.x == 0f) {
                                        phi_623_ = true;
                                    } else {
                                        phi_623_ = (_e453 > 1.5f);
                                    }
                                    let _e510 = phi_623_;
                                    phi_624_ = _e510;
                                } else {
                                    phi_624_ = false;
                                }
                                let _e512 = phi_624_;
                                let _e513 = (_e433 - _e475.x);
                                if (_e513 != _e513) {
                                    phi_5221_ = true;
                                } else {
                                    phi_5221_ = (0.000005f >= _e513);
                                }
                                let _e517 = phi_5221_;
                                let _e518 = select(_e513, 0.000005f, _e517);
                                if select(_e465, true, _e512) {
                                    if (_e475.x >= _e443) {
                                        phi_648_ = true;
                                    } else {
                                        phi_648_ = (_e469.x > 0f);
                                    }
                                    let _e524 = phi_648_;
                                    if _e524 {
                                        if (_e518 != _e518) {
                                            phi_5236_ = true;
                                        } else {
                                            phi_5236_ = (_e475.x <= _e518);
                                        }
                                        let _e528 = phi_5236_;
                                        phi_654_ = select(_e518, _e475.x, _e528);
                                    } else {
                                        phi_654_ = _e518;
                                    }
                                    let _e531 = phi_654_;
                                    phi_655_ = _e531;
                                } else {
                                    phi_655_ = _e518;
                                }
                                let _e533 = phi_655_;
                                let _e539 = (abs(_e469.x) + ((0.5f * _e432) * abs(_e487)));
                                if (_e539 != _e539) {
                                    phi_5251_ = true;
                                } else {
                                    phi_5251_ = (0.000000000001f >= _e539);
                                }
                                let _e544 = phi_5251_;
                                let _e546 = ((_e424 * _e533) / select(_e539, 0.000000000001f, _e544));
                                if (_e432 != _e432) {
                                    phi_5266_ = true;
                                } else {
                                    phi_5266_ = (_e546 <= _e432);
                                }
                                let _e550 = phi_5266_;
                                let _e551 = select(_e432, _e546, _e550);
                                let _e552 = (_e551 * _e551);
                                let _e553 = (_e469.x * _e551);
                                let _e555 = (_e469.y * _e551);
                                let _e557 = (_e469.z * _e551);
                                let _e559 = (_e469.w * _e551);
                                let _e568 = (0.125f * _e552);
                                let _e573 = ((_e475.x + (_e553 * 0.5f)) + (_e487 * _e568));
                                let _e576 = ((_e475.w + (_e559 * 0.5f)) + (_e493 * _e568));
                                let _e579 = (_e477 - ((_e427 * _e576) * _e576));
                                let _e584 = (_e573 * (_e444 + (_e573 * (_e399 - (_e401 * _e573)))));
                                let _e585 = (_e579 * ((_e475.y + (_e555 * 0.5f)) + (_e489 * _e568)));
                                let _e586 = (_e579 * ((_e475.z + (_e557 * 0.5f)) + (_e491 * _e568)));
                                let _e588 = ((_e579 + _e389) * _e576);
                                let _e593 = (0.5f * _e552);
                                let _e598 = ((_e475.x + _e553) + (_e584 * _e593));
                                let _e601 = ((_e475.w + _e559) + (_e588 * _e593));
                                let _e604 = (_e477 - ((_e427 * _e601) * _e601));
                                let _e622 = (_e552 * 0.16666667f);
                                let _e623 = ((_e487 + (_e584 * 2f)) * _e622);
                                let _e624 = ((_e489 + (_e585 * 2f)) * _e622);
                                let _e625 = ((_e491 + (_e586 * 2f)) * _e622);
                                let _e626 = ((_e493 + (_e588 * 2f)) * _e622);
                                let _e639 = (_e551 * 0.16666667f);
                                let _e640 = (((_e487 + (_e584 * 4f)) + (_e598 * (_e444 + (_e598 * (_e399 - (_e401 * _e598)))))) * _e639);
                                let _e641 = (((_e489 + (_e585 * 4f)) + (_e604 * ((_e475.y + _e555) + (_e585 * _e593)))) * _e639);
                                let _e642 = (((_e491 + (_e586 * 4f)) + (_e604 * ((_e475.z + _e557) + (_e586 * _e593)))) * _e639);
                                let _e643 = (((_e493 + (_e588 * 4f)) + ((_e604 + _e389) * _e601)) * _e639);
                                let _e644 = (_e553 + _e623);
                                let _e647 = (_e559 + _e626);
                                let _e648 = (_e475.x + _e644);
                                let _e649 = (_e475.w + _e647);
                                let _e651 = (_e475 + vec4<f32>(_e644, (_e555 + _e624), (_e557 + _e625), _e647));
                                let _e656 = (_e640 * _e551);
                                let _e657 = (_e641 * _e551);
                                let _e658 = (_e642 * _e551);
                                let _e659 = (_e643 * _e551);
                                let _e660 = ((_e623 * 3f) - _e656);
                                let _e661 = ((_e624 * 3f) - _e657);
                                let _e662 = ((_e625 * 3f) - _e658);
                                let _e663 = ((_e626 * 3f) - _e659);
                                let _e668 = (_e656 - (_e623 * 2f));
                                let _e669 = (_e657 - (_e624 * 2f));
                                let _e670 = (_e658 - (_e625 * 2f));
                                let _e671 = (_e659 - (_e626 * 2f));
                                if _e512 {
                                    if (_e475.w > 0f) {
                                        phi_820_ = (_e649 > 0f);
                                    } else {
                                        phi_820_ = true;
                                    }
                                    let _e676 = phi_820_;
                                    if _e676 {
                                        if (_e475.w < 0f) {
                                            phi_833_ = (_e649 >= 0f);
                                        } else {
                                            phi_833_ = false;
                                        }
                                        let _e680 = phi_833_;
                                        phi_834_ = _e680;
                                    } else {
                                        phi_834_ = true;
                                    }
                                    let _e682 = phi_834_;
                                    if _e682 {
                                        let _e684 = (_e475.w / (_e475.w - _e649));
                                        let _e698 = (_e684 - ((_e475.w + (_e684 * (_e559 + (_e684 * (_e663 + (_e684 * _e671)))))) / (_e559 + (_e684 * ((2f * _e663) + ((3f * _e684) * _e671))))));
                                        let _e700 = select(_e698, 0f, (_e698 < 0f));
                                        let _e702 = select(_e700, 1f, (_e700 > 1f));
                                        let _e718 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e702)) * _e702)) * _e702));
                                        if (_e718 >= _e443) {
                                            if (_e718 <= _e438) {
                                                let _e725 = (0.11270166f * _e702);
                                                let _e736 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e725)) * _e725)) * _e725));
                                                let _e743 = (2f * _e384);
                                                let _e744 = (_e252 * _e373);
                                                let _e748 = ((_e736 * (_e743 - (_e744 * _e736))) / ((1f - (_e274 * _e736)) * (1f - (_e275 * _e736))));
                                                let _e749 = (_e252 * (_e475.w + ((_e559 + ((_e663 + (_e671 * _e725)) * _e725)) * _e725)));
                                                let _e759 = (0.5f * _e702);
                                                let _e770 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e759)) * _e759)) * _e759));
                                                let _e780 = ((_e770 * (_e743 - (_e744 * _e770))) / ((1f - (_e274 * _e770)) * (1f - (_e275 * _e770))));
                                                let _e781 = (_e252 * (_e475.w + ((_e559 + ((_e663 + (_e671 * _e759)) * _e759)) * _e759)));
                                                let _e792 = (0.88729835f * _e702);
                                                let _e803 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e792)) * _e792)) * _e792));
                                                let _e813 = ((_e803 * (_e743 - (_e744 * _e803))) / ((1f - (_e274 * _e803)) * (1f - (_e275 * _e803))));
                                                let _e814 = (_e252 * (_e475.w + ((_e559 + ((_e663 + (_e671 * _e792)) * _e792)) * _e792)));
                                                let _e834 = ((_e551 * _e702) * 0.055555556f);
                                                let _e842 = global_1.member.member_1[3u];
                                                let _e847 = (_e718 * sqrt(_e718));
                                                let _e851 = ((1f - (3f * _e718)) + (_e380 * _e847));
                                                if (_e851 != _e851) {
                                                    phi_5281_ = true;
                                                } else {
                                                    phi_5281_ = (0f >= _e851);
                                                }
                                                let _e855 = phi_5281_;
                                                let _e863 = vec4<f32>((1f / _e718), ((_e842 + atan2((_e475.z + ((_e557 + ((_e662 + (_e670 * _e702)) * _e702)) * _e702)), (_e475.y + ((_e555 + ((_e661 + (_e669 * _e702)) * _e702)) * _e702)))) - (_e467.x + ((((_e252 * (_e748 + _e813)) * 5f) + ((_e252 * _e780) * 8f)) * _e834))), (sqrt(select(_e851, 0f, _e855)) / (_e384 + ((_e385 - _e373) * _e847))), (_e467.y + ((((((_e384 * ((1f / (_e736 * _e736)) + (_e749 * _e749))) + ((2f / _e736) * (_e384 + _e748))) + ((_e384 * ((1f / (_e803 * _e803)) + (_e814 * _e814))) + ((2f / _e803) * (_e384 + _e813)))) * 5f) + (((_e384 * ((1f / (_e770 * _e770)) + (_e781 * _e781))) + ((2f / _e770) * (_e384 + _e780))) * 8f)) * _e834)));
                                                phi_1053_ = _e863;
                                                phi_1054_ = _e863;
                                                phi_1055_ = (_e473.x <= 0f);
                                            } else {
                                                phi_1053_ = vec4<f32>();
                                                phi_1054_ = _e473;
                                                phi_1055_ = true;
                                            }
                                            let _e868 = phi_1053_;
                                            let _e870 = phi_1054_;
                                            let _e872 = phi_1055_;
                                            phi_1056_ = _e868;
                                            phi_1057_ = _e870;
                                            phi_1058_ = _e872;
                                        } else {
                                            phi_1056_ = vec4<f32>();
                                            phi_1057_ = _e473;
                                            phi_1058_ = true;
                                        }
                                        let _e874 = phi_1056_;
                                        let _e876 = phi_1057_;
                                        let _e878 = phi_1058_;
                                        phi_1062_ = _e876;
                                        phi_1063_ = _e874;
                                        phi_1064_ = _e878;
                                    } else {
                                        phi_1062_ = _e473;
                                        phi_1063_ = vec4<f32>();
                                        phi_1064_ = true;
                                    }
                                    let _e880 = phi_1062_;
                                    let _e882 = phi_1063_;
                                    let _e884 = phi_1064_;
                                    phi_1065_ = _e880;
                                    phi_1066_ = _e882;
                                    phi_1067_ = _e884;
                                } else {
                                    phi_1065_ = _e473;
                                    phi_1066_ = vec4<f32>();
                                    phi_1067_ = true;
                                }
                                let _e886 = phi_1065_;
                                let _e888 = phi_1066_;
                                let _e890 = phi_1067_;
                                if _e890 {
                                    let _e891 = (_e648 >= _e433);
                                    if _e891 {
                                        phi_1076_ = true;
                                    } else {
                                        phi_1076_ = (_e648 <= 0f);
                                    }
                                    let _e894 = phi_1076_;
                                    if _e465 {
                                        if (_e886.w < 1f) {
                                            let _e897 = (_e475.x != _e475.x);
                                            if _e897 {
                                                phi_5296_ = true;
                                            } else {
                                                phi_5296_ = (_e648 >= _e475.x);
                                            }
                                            let _e900 = phi_5296_;
                                            let _e902 = (select(_e475.x, _e648, _e900) > _e443);
                                            if _e902 {
                                                if _e897 {
                                                    phi_5311_ = true;
                                                } else {
                                                    phi_5311_ = (_e648 <= _e475.x);
                                                }
                                                let _e905 = phi_5311_;
                                                phi_1094_ = (select(_e475.x, _e648, _e905) < _e438);
                                            } else {
                                                phi_1094_ = bool();
                                            }
                                            let _e909 = phi_1094_;
                                            phi_1096_ = _e909;
                                            phi_1097_ = !(_e902);
                                        } else {
                                            phi_1096_ = bool();
                                            phi_1097_ = true;
                                        }
                                        let _e912 = phi_1096_;
                                        let _e914 = phi_1097_;
                                        phi_1098_ = _e912;
                                        phi_1099_ = _e914;
                                    } else {
                                        phi_1098_ = bool();
                                        phi_1099_ = true;
                                    }
                                    let _e916 = phi_1098_;
                                    let _e918 = phi_1099_;
                                    let _e919 = select(_e916, false, _e918);
                                    if _e919 {
                                        phi_1123_ = true;
                                    } else {
                                        if _e894 {
                                            phi_1122_ = false;
                                        } else {
                                            if _e512 {
                                                phi_1121_ = true;
                                            } else {
                                                if _e465 {
                                                    phi_1120_ = true;
                                                } else {
                                                    phi_1120_ = (_e252 != 0f);
                                                }
                                                let _e922 = phi_1120_;
                                                phi_1121_ = _e922;
                                            }
                                            let _e924 = phi_1121_;
                                            phi_1122_ = _e924;
                                        }
                                        let _e926 = phi_1122_;
                                        phi_1123_ = _e926;
                                    }
                                    let _e928 = phi_1123_;
                                    if _e928 {
                                        if _e894 {
                                            let _e930 = select(_e438, _e443, (_e648 <= 0f));
                                            let _e931 = (_e475.x - _e930);
                                            let _e934 = (_e931 / (_e931 - (_e648 - _e930)));
                                            let _e948 = (_e934 - ((_e931 + (_e934 * (_e553 + (_e934 * (_e660 + (_e934 * _e668)))))) / (_e553 + (_e934 * ((2f * _e660) + ((3f * _e934) * _e668))))));
                                            let _e950 = select(_e948, 0f, (_e948 < 0f));
                                            let _e952 = select(_e950, 1f, (_e950 > 1f));
                                            phi_1190_ = (_e475 + vec4<f32>(((_e553 + ((_e660 + (_e668 * _e952)) * _e952)) * _e952), ((_e555 + ((_e661 + (_e669 * _e952)) * _e952)) * _e952), ((_e557 + ((_e662 + (_e670 * _e952)) * _e952)) * _e952), ((_e559 + ((_e663 + (_e671 * _e952)) * _e952)) * _e952)));
                                            phi_1191_ = _e952;
                                        } else {
                                            phi_1190_ = _e651;
                                            phi_1191_ = 1f;
                                        }
                                        let _e976 = phi_1190_;
                                        let _e978 = phi_1191_;
                                        let _e979 = (0.11270166f * _e978);
                                        let _e990 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e979)) * _e979)) * _e979));
                                        let _e997 = (2f * _e384);
                                        let _e998 = (_e252 * _e373);
                                        let _e1002 = ((_e990 * (_e997 - (_e998 * _e990))) / ((1f - (_e274 * _e990)) * (1f - (_e275 * _e990))));
                                        let _e1003 = (_e252 * (_e475.w + ((_e559 + ((_e663 + (_e671 * _e979)) * _e979)) * _e979)));
                                        let _e1013 = (0.5f * _e978);
                                        let _e1024 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e1013)) * _e1013)) * _e1013));
                                        let _e1034 = ((_e1024 * (_e997 - (_e998 * _e1024))) / ((1f - (_e274 * _e1024)) * (1f - (_e275 * _e1024))));
                                        let _e1035 = (_e252 * (_e475.w + ((_e559 + ((_e663 + (_e671 * _e1013)) * _e1013)) * _e1013)));
                                        let _e1046 = (0.88729835f * _e978);
                                        let _e1057 = (_e475.x + ((_e553 + ((_e660 + (_e668 * _e1046)) * _e1046)) * _e1046));
                                        let _e1067 = ((_e1057 * (_e997 - (_e998 * _e1057))) / ((1f - (_e274 * _e1057)) * (1f - (_e275 * _e1057))));
                                        let _e1068 = (_e252 * (_e475.w + ((_e559 + ((_e663 + (_e671 * _e1046)) * _e1046)) * _e1046)));
                                        let _e1087 = (_e551 * _e978);
                                        let _e1088 = (_e1087 * 0.055555556f);
                                        let _e1089 = ((((_e252 * (_e1002 + _e1067)) * 5f) + ((_e252 * _e1034) * 8f)) * _e1088);
                                        let _e1090 = ((((((_e384 * ((1f / (_e990 * _e990)) + (_e1003 * _e1003))) + ((2f / _e990) * (_e384 + _e1002))) + ((_e384 * ((1f / (_e1057 * _e1057)) + (_e1068 * _e1068))) + ((2f / _e1057) * (_e384 + _e1067)))) * 5f) + (((_e384 * ((1f / (_e1024 * _e1024)) + (_e1035 * _e1035))) + ((2f / _e1024) * (_e384 + _e1034))) * 8f)) * _e1088);
                                        if _e919 {
                                            let _e1096 = global_1.member.member_5[3u];
                                            let _e1097 = (4.8f * _e1096);
                                            let _e1099 = (6.5f + (1.4f * _e437));
                                            let _e1100 = (3.6f * _e1099);
                                            if (_e442 != _e442) {
                                                phi_5326_ = true;
                                            } else {
                                                phi_5326_ = (_e1100 <= _e442);
                                            }
                                            let _e1104 = phi_5326_;
                                            let _e1105 = select(_e442, _e1100, _e1104);
                                            let _e1106 = (1f / _e1105);
                                            let _e1110 = global_1.member.member_5[2u];
                                            if (_e1110 <= 0f) {
                                                phi_2490_ = vec4<f32>();
                                                phi_2491_ = true;
                                                phi_2492_ = false;
                                            } else {
                                                if (_e886.w >= 0.99999f) {
                                                    phi_2487_ = vec4<f32>();
                                                    phi_2488_ = true;
                                                    phi_2489_ = false;
                                                } else {
                                                    let _e1115 = (_e475.w != _e475.w);
                                                    if _e1115 {
                                                        phi_5341_ = true;
                                                    } else {
                                                        phi_5341_ = (_e976.w <= _e475.w);
                                                    }
                                                    let _e1118 = phi_5341_;
                                                    if (select(_e475.w, _e976.w, _e1118) >= _e1097) {
                                                        phi_2484_ = vec4<f32>();
                                                        phi_2485_ = true;
                                                        phi_2486_ = false;
                                                    } else {
                                                        if _e1115 {
                                                            phi_5356_ = true;
                                                        } else {
                                                            phi_5356_ = (_e976.w >= _e475.w);
                                                        }
                                                        let _e1123 = phi_5356_;
                                                        let _e1125 = (_e1096 * -4.8f);
                                                        if (select(_e475.w, _e976.w, _e1123) <= _e1125) {
                                                            phi_2481_ = vec4<f32>();
                                                            phi_2482_ = true;
                                                            phi_2483_ = false;
                                                        } else {
                                                            let _e1128 = (_e475.x != _e475.x);
                                                            if _e1128 {
                                                                phi_5371_ = true;
                                                            } else {
                                                                phi_5371_ = (_e976.x <= _e475.x);
                                                            }
                                                            let _e1131 = phi_5371_;
                                                            if (select(_e475.x, _e976.x, _e1131) >= _e438) {
                                                                phi_2478_ = vec4<f32>();
                                                                phi_2479_ = true;
                                                                phi_2480_ = false;
                                                            } else {
                                                                if _e1128 {
                                                                    phi_5386_ = true;
                                                                } else {
                                                                    phi_5386_ = (_e976.x >= _e475.x);
                                                                }
                                                                let _e1136 = phi_5386_;
                                                                let _e1138 = (select(_e475.x, _e976.x, _e1136) <= _e1106);
                                                                if _e1138 {
                                                                    phi_2476_ = vec4<f32>();
                                                                    phi_2477_ = false;
                                                                } else {
                                                                    let _e1139 = (_e976.x - _e475.x);
                                                                    let _e1141 = (_e976.y - _e475.y);
                                                                    let _e1143 = (_e976.z - _e475.z);
                                                                    let _e1144 = (_e976.w - _e475.w);
                                                                    if (_e1139 == 0f) {
                                                                        phi_1410_ = vec2<f32>(0f, 1f);
                                                                    } else {
                                                                        let _e1147 = ((_e1106 - _e475.x) / _e1139);
                                                                        let _e1149 = ((_e438 - _e475.x) / _e1139);
                                                                        let _e1150 = (_e1147 != _e1147);
                                                                        if _e1150 {
                                                                            phi_5401_ = true;
                                                                        } else {
                                                                            phi_5401_ = (_e1149 <= _e1147);
                                                                        }
                                                                        let _e1153 = phi_5401_;
                                                                        let _e1154 = select(_e1147, _e1149, _e1153);
                                                                        if (_e1154 != _e1154) {
                                                                            phi_5416_ = true;
                                                                        } else {
                                                                            phi_5416_ = (0f >= _e1154);
                                                                        }
                                                                        let _e1158 = phi_5416_;
                                                                        if _e1150 {
                                                                            phi_5431_ = true;
                                                                        } else {
                                                                            phi_5431_ = (_e1149 >= _e1147);
                                                                        }
                                                                        let _e1162 = phi_5431_;
                                                                        let _e1163 = select(_e1147, _e1149, _e1162);
                                                                        if (_e1163 != _e1163) {
                                                                            phi_5446_ = true;
                                                                        } else {
                                                                            phi_5446_ = (1f <= _e1163);
                                                                        }
                                                                        let _e1167 = phi_5446_;
                                                                        phi_1410_ = vec2<f32>(select(_e1154, 0f, _e1158), select(_e1163, 1f, _e1167));
                                                                    }
                                                                    let _e1171 = phi_1410_;
                                                                    if (_e1144 == 0f) {
                                                                        phi_1429_ = vec2<f32>(0f, 1f);
                                                                    } else {
                                                                        let _e1176 = ((_e1125 - _e475.w) / _e1144);
                                                                        let _e1178 = ((_e1097 - _e475.w) / _e1144);
                                                                        let _e1179 = (_e1176 != _e1176);
                                                                        if _e1179 {
                                                                            phi_5461_ = true;
                                                                        } else {
                                                                            phi_5461_ = (_e1178 <= _e1176);
                                                                        }
                                                                        let _e1182 = phi_5461_;
                                                                        let _e1183 = select(_e1176, _e1178, _e1182);
                                                                        if (_e1183 != _e1183) {
                                                                            phi_5476_ = true;
                                                                        } else {
                                                                            phi_5476_ = (0f >= _e1183);
                                                                        }
                                                                        let _e1187 = phi_5476_;
                                                                        if _e1179 {
                                                                            phi_5491_ = true;
                                                                        } else {
                                                                            phi_5491_ = (_e1178 >= _e1176);
                                                                        }
                                                                        let _e1191 = phi_5491_;
                                                                        let _e1192 = select(_e1176, _e1178, _e1191);
                                                                        if (_e1192 != _e1192) {
                                                                            phi_5506_ = true;
                                                                        } else {
                                                                            phi_5506_ = (1f <= _e1192);
                                                                        }
                                                                        let _e1196 = phi_5506_;
                                                                        phi_1429_ = vec2<f32>(select(_e1183, 0f, _e1187), select(_e1192, 1f, _e1196));
                                                                    }
                                                                    let _e1200 = phi_1429_;
                                                                    if (_e1171.x != _e1171.x) {
                                                                        phi_5521_ = true;
                                                                    } else {
                                                                        phi_5521_ = (_e1200.x >= _e1171.x);
                                                                    }
                                                                    let _e1206 = phi_5521_;
                                                                    let _e1207 = select(_e1171.x, _e1200.x, _e1206);
                                                                    if (_e1171.y != _e1171.y) {
                                                                        phi_5536_ = true;
                                                                    } else {
                                                                        phi_5536_ = (_e1200.y <= _e1171.y);
                                                                    }
                                                                    let _e1211 = phi_5536_;
                                                                    let _e1212 = select(_e1171.y, _e1200.y, _e1211);
                                                                    if (_e1212 <= _e1207) {
                                                                        phi_2471_ = vec4<f32>();
                                                                        phi_2472_ = true;
                                                                    } else {
                                                                        let _e1214 = (_e385 * _e1087);
                                                                        let _e1215 = (_e373 * _e1087);
                                                                        let _e1216 = (_e475.x + _e976.x);
                                                                        let _e1218 = (_e1216 * 0.5f);
                                                                        let _e1219 = ((_e475.w + _e976.w) * 0.5f);
                                                                        let _e1225 = (_e1214 * _e1214);
                                                                        let _e1228 = ((((_e1141 * _e1141) + (_e1143 * _e1143)) + (_e1144 * _e1144)) - ((_e1225 * _e1219) * _e1219));
                                                                        let _e1230 = (_e1228 - (_e1215 * _e1215));
                                                                        let _e1231 = (_e1215 - _e1214);
                                                                        let _e1243 = ((_e1216 * 0.25f) * ((_e1225 - _e1228) + (_e1218 * ((3f * (_e1230 + (_e1231 * _e1231))) - (((_e380 * _e252) * _e1230) * _e1218)))));
                                                                        let _e1244 = (_e1212 - _e1207);
                                                                        let _e1246 = ((2f * _e303) / _e229);
                                                                        let _e1248 = (_e1207 + (0.5f * _e1244));
                                                                        let _e1254 = ((_e475.x + (_e1139 * _e1248)) - ((_e1243 * _e1248) * (1f - _e1248)));
                                                                        if (_e1106 <= _e438) {
                                                                        } else {
                                                                            phi_6406_ = true;
                                                                            phi_5166_ = bool();
                                                                            phi_5165_ = bool();
                                                                            phi_5164_ = bool();
                                                                            phi_5163_ = bool();
                                                                            phi_5162_ = bool();
                                                                            phi_5160_ = vec4<f32>();
                                                                            phi_5159_ = vec4<f32>();
                                                                            phi_5158_ = vec2<f32>();
                                                                            phi_5156_ = f32();
                                                                            phi_5155_ = f32();
                                                                            phi_5154_ = f32();
                                                                            phi_5153_ = f32();
                                                                            phi_5152_ = f32();
                                                                            phi_5151_ = f32();
                                                                            phi_5150_ = f32();
                                                                            phi_5149_ = f32();
                                                                            phi_5148_ = f32();
                                                                            phi_5147_ = f32();
                                                                            phi_5146_ = f32();
                                                                            phi_5145_ = f32();
                                                                            phi_5144_ = f32();
                                                                            phi_5143_ = f32();
                                                                            break;
                                                                        }
                                                                        let _e1257 = select(_e1254, _e1106, (_e1254 < _e1106));
                                                                        let _e1260 = (1f / select(_e1257, _e438, (_e1257 > _e438)));
                                                                        if (_e1260 < 8f) {
                                                                            if (_e1260 < 4f) {
                                                                                let _e1405 = global_1.member.member_6[0u];
                                                                                let _e1409 = global_1.member.member_6[1u];
                                                                                let _e1411 = ((_e1260 - 2f) * 0.5f);
                                                                                if (_e1411 != _e1411) {
                                                                                    phi_5551_ = true;
                                                                                } else {
                                                                                    phi_5551_ = (0f >= _e1411);
                                                                                }
                                                                                let _e1415 = phi_5551_;
                                                                                let _e1416 = select(_e1411, 0f, _e1415);
                                                                                let _e1417 = (1f - _e1416);
                                                                                phi_1579_ = vec4<f32>(((_e1405.x * _e1417) + (_e1409.x * _e1416)), ((_e1405.y * _e1417) + (_e1409.y * _e1416)), ((_e1405.z * _e1417) + (_e1409.z * _e1416)), ((_e1405.w * _e1417) + (_e1409.w * _e1416)));
                                                                            } else {
                                                                                let _e1373 = global_1.member.member_6[1u];
                                                                                let _e1377 = global_1.member.member_6[2u];
                                                                                let _e1379 = ((_e1260 - 4f) * 0.25f);
                                                                                let _e1380 = (1f - _e1379);
                                                                                phi_1579_ = vec4<f32>(((_e1373.x * _e1380) + (_e1377.x * _e1379)), ((_e1373.y * _e1380) + (_e1377.y * _e1379)), ((_e1373.z * _e1380) + (_e1377.z * _e1379)), ((_e1373.w * _e1380) + (_e1377.w * _e1379)));
                                                                            }
                                                                            let _e1440 = phi_1579_;
                                                                            phi_1681_ = _e1440;
                                                                        } else {
                                                                            if (_e1260 < 16f) {
                                                                                let _e1338 = global_1.member.member_6[2u];
                                                                                let _e1342 = global_1.member.member_6[3u];
                                                                                let _e1344 = ((_e1260 - 8f) * 0.125f);
                                                                                let _e1345 = (1f - _e1344);
                                                                                phi_1680_ = vec4<f32>(((_e1338.x * _e1345) + (_e1342.x * _e1344)), ((_e1338.y * _e1345) + (_e1342.y * _e1344)), ((_e1338.z * _e1345) + (_e1342.z * _e1344)), ((_e1338.w * _e1345) + (_e1342.w * _e1344)));
                                                                            } else {
                                                                                if (_e1260 < 32f) {
                                                                                    let _e1304 = global_1.member.member_6[3u];
                                                                                    let _e1308 = global_1.member.member_6[4u];
                                                                                    let _e1310 = ((_e1260 - 16f) * 0.0625f);
                                                                                    let _e1311 = (1f - _e1310);
                                                                                    phi_1679_ = vec4<f32>(((_e1304.x * _e1311) + (_e1308.x * _e1310)), ((_e1304.y * _e1311) + (_e1308.y * _e1310)), ((_e1304.z * _e1311) + (_e1308.z * _e1310)), ((_e1304.w * _e1311) + (_e1308.w * _e1310)));
                                                                                } else {
                                                                                    let _e1267 = global_1.member.member_6[4u];
                                                                                    let _e1271 = global_1.member.member_6[5u];
                                                                                    let _e1273 = ((_e1260 - 32f) * 0.03125f);
                                                                                    if (_e1273 != _e1273) {
                                                                                        phi_5566_ = true;
                                                                                    } else {
                                                                                        phi_5566_ = (1f <= _e1273);
                                                                                    }
                                                                                    let _e1277 = phi_5566_;
                                                                                    let _e1278 = select(_e1273, 1f, _e1277);
                                                                                    let _e1279 = (1f - _e1278);
                                                                                    phi_1679_ = vec4<f32>(((_e1267.x * _e1279) + (_e1271.x * _e1278)), ((_e1267.y * _e1279) + (_e1271.y * _e1278)), ((_e1267.z * _e1279) + (_e1271.z * _e1278)), ((_e1267.w * _e1279) + (_e1271.w * _e1278)));
                                                                                }
                                                                                let _e1334 = phi_1679_;
                                                                                phi_1680_ = _e1334;
                                                                            }
                                                                            let _e1368 = phi_1680_;
                                                                            phi_1681_ = _e1368;
                                                                        }
                                                                        let _e1442 = phi_1681_;
                                                                        let _e1444 = (_e1096 * _e1442.y);
                                                                        let _e1447 = ((_e475.w + (_e1207 * _e1144)) / _e1444);
                                                                        let _e1449 = ((_e1144 * _e1244) / _e1444);
                                                                        let _e1450 = (_e1447 + _e1449);
                                                                        let _e1451 = (_e1447 != _e1447);
                                                                        if _e1451 {
                                                                            phi_5581_ = true;
                                                                        } else {
                                                                            phi_5581_ = (_e1450 <= _e1447);
                                                                        }
                                                                        let _e1454 = phi_5581_;
                                                                        if (select(_e1447, _e1450, _e1454) >= 4f) {
                                                                            phi_2461_ = vec4<f32>();
                                                                            phi_2462_ = true;
                                                                            phi_2463_ = false;
                                                                        } else {
                                                                            if _e1451 {
                                                                                phi_5596_ = true;
                                                                            } else {
                                                                                phi_5596_ = (_e1450 >= _e1447);
                                                                            }
                                                                            let _e1459 = phi_5596_;
                                                                            let _e1461 = (select(_e1447, _e1450, _e1459) <= -4f);
                                                                            if _e1461 {
                                                                                phi_2459_ = vec4<f32>();
                                                                                phi_2460_ = false;
                                                                            } else {
                                                                                if (_e1449 == 0f) {
                                                                                    phi_1720_ = vec2<f32>(0f, 1f);
                                                                                } else {
                                                                                    let _e1464 = ((-4f - _e1447) / _e1449);
                                                                                    let _e1466 = ((4f - _e1447) / _e1449);
                                                                                    let _e1467 = (_e1464 != _e1464);
                                                                                    if _e1467 {
                                                                                        phi_5611_ = true;
                                                                                    } else {
                                                                                        phi_5611_ = (_e1466 <= _e1464);
                                                                                    }
                                                                                    let _e1470 = phi_5611_;
                                                                                    let _e1471 = select(_e1464, _e1466, _e1470);
                                                                                    if (_e1471 != _e1471) {
                                                                                        phi_5626_ = true;
                                                                                    } else {
                                                                                        phi_5626_ = (0f >= _e1471);
                                                                                    }
                                                                                    let _e1475 = phi_5626_;
                                                                                    if _e1467 {
                                                                                        phi_5641_ = true;
                                                                                    } else {
                                                                                        phi_5641_ = (_e1466 >= _e1464);
                                                                                    }
                                                                                    let _e1479 = phi_5641_;
                                                                                    let _e1480 = select(_e1464, _e1466, _e1479);
                                                                                    if (_e1480 != _e1480) {
                                                                                        phi_5656_ = true;
                                                                                    } else {
                                                                                        phi_5656_ = (1f <= _e1480);
                                                                                    }
                                                                                    let _e1484 = phi_5656_;
                                                                                    phi_1720_ = vec2<f32>(select(_e1471, 0f, _e1475), select(_e1480, 1f, _e1484));
                                                                                }
                                                                                let _e1488 = phi_1720_;
                                                                                let _e1492 = (_e1207 + (_e1244 * _e1488.x));
                                                                                let _e1494 = (_e1244 * (_e1488.y - _e1488.x));
                                                                                let _e1496 = (_e1447 + (_e1449 * _e1488.x));
                                                                                let _e1498 = ((_e1144 * _e1494) / _e1444);
                                                                                let _e1499 = (_e1496 + _e1498);
                                                                                let _e1500 = function_6(_e1496, _e1499, 0.19f);
                                                                                let _e1503 = (_e1500.x * 0.21f);
                                                                                let _e1505 = function_6(_e1496, _e1499, 0.77f);
                                                                                let _e1510 = function_6(_e1496, _e1499, 1.85f);
                                                                                let _e1513 = (_e1510.x * 0.053f);
                                                                                let _e1517 = ((_e1503 + (_e1505.x * 0.19f)) + _e1513);
                                                                                if (_e1517 <= 0.000001f) {
                                                                                    phi_2454_ = vec4<f32>();
                                                                                    phi_2455_ = true;
                                                                                } else {
                                                                                    let _e1520 = ((((_e1500.y * 0.21f) + (_e1505.y * 0.19f)) + (_e1510.y * 0.053f)) / _e1517);
                                                                                    let _e1522 = select(_e1520, 0f, (_e1520 < 0f));
                                                                                    let _e1526 = (_e1492 + (_e1494 * select(_e1522, 1f, (_e1522 > 1f))));
                                                                                    let _e1534 = (_e475.w + (_e1144 * _e1526));
                                                                                    let _e1538 = ((_e475.x + (_e1139 * _e1526)) - ((_e1243 * _e1526) * (1f - _e1526)));
                                                                                    if (_e1538 <= _e1106) {
                                                                                        phi_2444_ = vec4<f32>();
                                                                                        phi_2445_ = true;
                                                                                        phi_2446_ = false;
                                                                                    } else {
                                                                                        let _e1540 = (_e1538 >= _e438);
                                                                                        if _e1540 {
                                                                                            phi_2442_ = vec4<f32>();
                                                                                            phi_2443_ = false;
                                                                                        } else {
                                                                                            let _e1541 = (1f / _e1538);
                                                                                            let _e1542 = (_e1541 / _e1099);
                                                                                            let _e1544 = ((_e1542 * _e1542) * _e1542);
                                                                                            let _e1547 = (5f * (1f - (_e1541 / _e1105)));
                                                                                            let _e1549 = select(_e1547, 0f, (_e1547 < 0f));
                                                                                            let _e1551 = select(_e1549, 1f, (_e1549 > 1f));
                                                                                            let _e1556 = (_e437 * _e1538);
                                                                                            let _e1558 = (16f * (1f - _e1556));
                                                                                            if (_e1558 != _e1558) {
                                                                                                phi_5677_ = true;
                                                                                            } else {
                                                                                                phi_5677_ = (1f <= _e1558);
                                                                                            }
                                                                                            let _e1562 = phi_5677_;
                                                                                            let _e1563 = select(_e1558, 1f, _e1562);
                                                                                            let _e1571 = ((((_e1551 * _e1551) * (3f - (2f * _e1551))) * ((_e1563 * _e1563) * (3f - (2f * _e1563)))) / (1f + (_e1544 * _e1544)));
                                                                                            let _e1573 = (_e1538 * sqrt(_e1538));
                                                                                            let _e1574 = (_e252 * _e1573);
                                                                                            let _e1575 = (1f + _e1574);
                                                                                            let _e1576 = (_e1573 / _e1575);
                                                                                            let _e1577 = (_e1534 * _e1534);
                                                                                            let _e1579 = ((_e266 * _e1538) * _e1538);
                                                                                            let _e1581 = (1f + (_e1579 * _e1577));
                                                                                            let _e1583 = (1f + (_e1574 * _e1577));
                                                                                            let _e1586 = (1f - _e1577);
                                                                                            let _e1593 = ((_e1575 * _e1575) - (_e1538 * (((1f + _e1579) * _e1586) + (((2f * _e1583) * _e1583) / _e1581))));
                                                                                            if (_e1593 != _e1593) {
                                                                                                phi_5698_ = true;
                                                                                            } else {
                                                                                                phi_5698_ = (0.00000001f >= _e1593);
                                                                                            }
                                                                                            let _e1600 = phi_5698_;
                                                                                            let _e1603 = (((_e384 * _e1575) - (_e373 * _e1573)) / sqrt(select(_e1593, 0.00000001f, _e1600)));
                                                                                            let _e1605 = (_e1110 * _e1442.x);
                                                                                            let _e1613 = ((((((_e1605 * _e1517) * _e1571) * _e1603) * _e1581) * _e1541) * ((_e1087 * _e1494) / _e1444));
                                                                                            let _e1614 = (_e1613 <= 0.000001f);
                                                                                            if _e1614 {
                                                                                                phi_2441_ = vec4<f32>();
                                                                                            } else {
                                                                                                let _e1618 = (_e467.y + (_e1090 * _e1526));
                                                                                                let _e1620 = ((_e1246 * _e1618) * _e1538);
                                                                                                let _e1626 = (((_e1139 + (_e1243 * ((2f * _e1526) - 1f))) * _e1494) * _e1541);
                                                                                                let _e1631 = ((((_e1215 / _e1586) + _e1089) - (_e1576 * _e1090)) * _e1494);
                                                                                                let _e1632 = (_e1534 / _e1444);
                                                                                                let _e1634 = (0.42f + abs(_e1632));
                                                                                                let _e1651 = sqrt(((_e1620 * _e1620) + ((((0.085f * (((_e1626 * _e1626) + ((0.028f * _e1631) * _e1631)) + ((0.00024f * _e1498) * _e1498))) * _e1634) * _e1634) / ((_e1634 * _e1634) + (_e1498 * _e1498)))));
                                                                                                let _e1654 = ((_e437 * sqrt(_e437)) + _e252);
                                                                                                let _e1655 = (8.5f * _e1654);
                                                                                                let _e1659 = global_1.member.member[3u];
                                                                                                let _e1661 = ((_e1659 - _e1618) / _e1655);
                                                                                                let _e1662 = floor(_e1661);
                                                                                                let _e1663 = (_e1661 - _e1662);
                                                                                                let _e1665 = ((2f * _e1663) - 0.5f);
                                                                                                let _e1667 = select(_e1665, 0f, (_e1665 < 0f));
                                                                                                let _e1669 = select(_e1667, 1f, (_e1667 > 1f));
                                                                                                let _e1673 = ((_e1669 * _e1669) * (3f - (2f * _e1669)));
                                                                                                let _e1674 = (_e1576 * _e1655);
                                                                                                let _e1678 = global_1.member.member_1[3u];
                                                                                                let _e1682 = (((_e1678 + atan2((_e475.z + (_e1143 * _e1526)), (_e475.y + (_e1141 * _e1526)))) - (_e467.x + (_e1089 * _e1526))) * 0.15915494f);
                                                                                                let _e1684 = (_e1682 - floor(_e1682));
                                                                                                let _e1685 = log(_e1556);
                                                                                                if (_e1673 < 1f) {
                                                                                                    let _e1687 = (_e1662 * 0.618034f);
                                                                                                    let _e1693 = function_5(((3.1f * (_e1687 - floor(_e1687))) - _e1685), _e1684, _e1632, (_e1674 * _e1663), _e1651);
                                                                                                    phi_1975_ = (_e1693 * (1f - _e1673));
                                                                                                } else {
                                                                                                    phi_1975_ = vec2<f32>(0f, 0f);
                                                                                                }
                                                                                                let _e1697 = phi_1975_;
                                                                                                if (_e1673 > 0f) {
                                                                                                    let _e1700 = ((_e1662 + 1f) * 0.618034f);
                                                                                                    let _e1707 = function_5(((3.1f * (_e1700 - floor(_e1700))) - _e1685), _e1684, _e1632, (_e1674 * (_e1663 - 1f)), _e1651);
                                                                                                    phi_1998_ = vec2<f32>((_e1697.x + (_e1707.x * _e1673)), (_e1697.y + (_e1707.y * _e1673)));
                                                                                                } else {
                                                                                                    phi_1998_ = _e1697;
                                                                                                }
                                                                                                let _e1718 = phi_1998_;
                                                                                                let _e1725 = sqrt((1f - ((2f * _e1673) * (1f - _e1673))));
                                                                                                let _e1726 = (_e1718.x / _e1725);
                                                                                                let _e1729 = exp2((3.65f * _e1726));
                                                                                                let _e1733 = (0.12f + (_e1729 / (1f + (0.24f * _e1729))));
                                                                                                let _e1735 = ((0.32f * _e1613) * _e1733);
                                                                                                let _e1736 = (_e1503 / _e1517);
                                                                                                let _e1745 = (_e1442.w * exp2((((2.4f + (1.05f * _e1442.w)) * (_e1718.y / _e1725)) + (0.85f * _e1726))));
                                                                                                let _e1748 = (_e1745 / (1f + (0.25f * _e1745)));
                                                                                                let _e1760 = (1f - sqrt(_e1556));
                                                                                                if (_e1760 != _e1760) {
                                                                                                    phi_5740_ = true;
                                                                                                } else {
                                                                                                    phi_5740_ = (0f >= _e1760);
                                                                                                }
                                                                                                let _e1764 = phi_5740_;
                                                                                                let _e1771 = (((_e1442.z * sqrt(sqrt(((((17.651384f * _e1556) * _e1556) * _e1556) * select(_e1760, 0f, _e1764))))) * (((0.82f + (0.18f * _e1736)) + (0.23f * (_e1513 / _e1517))) + (0.115f * _e1748))) / _e1603);
                                                                                                let _e1776 = ((0.32f + (0.38f * _e1736)) * (0.15f + (1.13f * _e1748)));
                                                                                                if (_e1771 != _e1771) {
                                                                                                    phi_5755_ = true;
                                                                                                } else {
                                                                                                    phi_5755_ = (1.85f <= _e1771);
                                                                                                }
                                                                                                let _e1780 = phi_5755_;
                                                                                                let _e1782 = function_4(select(_e1771, 1.85f, _e1780));
                                                                                                let _e1784 = (_e1782.x * _e1776);
                                                                                                let _e1786 = (_e1782.y * _e1776);
                                                                                                let _e1788 = (_e1782.z * _e1776);
                                                                                                if (_e1496 > 0f) {
                                                                                                    phi_2070_ = (_e1499 > 0f);
                                                                                                } else {
                                                                                                    phi_2070_ = true;
                                                                                                }
                                                                                                let _e1793 = phi_2070_;
                                                                                                if _e1793 {
                                                                                                    if (_e1496 < 0f) {
                                                                                                        phi_2083_ = (_e1499 < 0f);
                                                                                                    } else {
                                                                                                        phi_2083_ = true;
                                                                                                    }
                                                                                                    let _e1798 = phi_2083_;
                                                                                                    if _e1798 {
                                                                                                        let _e1803 = ((1f - _e886.w) * (1f - exp2((-1.442695f * _e1735))));
                                                                                                        phi_2110_ = vec4<f32>((_e886.x + (_e1784 * _e1803)), (_e886.y + (_e1786 * _e1803)), (_e886.z + (_e1788 * _e1803)), (_e886.w + _e1803));
                                                                                                    } else {
                                                                                                        phi_2110_ = vec4<f32>();
                                                                                                    }
                                                                                                    let _e1816 = phi_2110_;
                                                                                                    phi_2112_ = _e1816;
                                                                                                    phi_2113_ = !(_e1798);
                                                                                                } else {
                                                                                                    phi_2112_ = vec4<f32>();
                                                                                                    phi_2113_ = true;
                                                                                                }
                                                                                                let _e1819 = phi_2112_;
                                                                                                let _e1821 = phi_2113_;
                                                                                                if _e1821 {
                                                                                                    let _e1823 = (_e1496 / -(_e1498));
                                                                                                    let _e1825 = select(_e1823, 0f, (_e1823 < 0f));
                                                                                                    let _e1827 = select(_e1825, 1f, (_e1825 > 1f));
                                                                                                    let _e1829 = (_e1492 + (_e1494 * _e1827));
                                                                                                    let _e1835 = ((1f - _e886.w) * (1f - exp2(((-1.442695f * _e1827) * _e1735))));
                                                                                                    let _e1840 = (_e886.x + (_e1784 * _e1835));
                                                                                                    let _e1842 = (_e886.y + (_e1786 * _e1835));
                                                                                                    let _e1844 = (_e886.z + (_e1788 * _e1835));
                                                                                                    let _e1845 = (_e886.w + _e1835);
                                                                                                    let _e1846 = vec4<f32>(_e1840, _e1842, _e1844, _e1845);
                                                                                                    let _e1856 = ((_e475.x + (_e1139 * _e1829)) - ((_e1243 * _e1829) * (1f - _e1829)));
                                                                                                    if (_e1856 > _e1106) {
                                                                                                        if (_e1856 < _e438) {
                                                                                                            let _e1864 = (_e1856 * sqrt(_e1856));
                                                                                                            let _e1868 = ((1f - (3f * _e1856)) + (_e380 * _e1864));
                                                                                                            if (_e1868 != _e1868) {
                                                                                                                phi_5770_ = true;
                                                                                                            } else {
                                                                                                                phi_5770_ = (0f >= _e1868);
                                                                                                            }
                                                                                                            let _e1872 = phi_5770_;
                                                                                                            let _e1878 = (sqrt(select(_e1868, 0f, _e1872)) / (_e384 + ((_e385 - _e373) * _e1864)));
                                                                                                            let _e1879 = (1f / _e1856);
                                                                                                            let _e1882 = ((_e1678 + atan2((_e475.z + (_e1143 * _e1829)), (_e475.y + (_e1141 * _e1829)))) - (_e467.x + (_e1089 * _e1829)));
                                                                                                            let _e1887 = (((abs(_e1144) * _e1856) * _e1878) / _e1087);
                                                                                                            let _e1889 = select(_e1887, 0.08f, (_e1887 < 0.08f));
                                                                                                            let _e1900 = (_e437 / _e1879);
                                                                                                            let _e1905 = (1f - sqrt(_e1900));
                                                                                                            if (_e1905 != _e1905) {
                                                                                                                phi_5794_ = true;
                                                                                                            } else {
                                                                                                                phi_5794_ = (0f >= _e1905);
                                                                                                            }
                                                                                                            let _e1909 = phi_5794_;
                                                                                                            let _e1915 = ((_e256 * _e261) * cos((_e1882 - _e1678)));
                                                                                                            let _e1916 = (_e256 * _e262);
                                                                                                            let _e1920 = (_e279 + (_e1879 * (_e1879 - (2f * _e1915))));
                                                                                                            if (_e1920 != _e1920) {
                                                                                                                phi_5809_ = true;
                                                                                                            } else {
                                                                                                                phi_5809_ = (0.0001f >= _e1920);
                                                                                                            }
                                                                                                            let _e1924 = phi_5809_;
                                                                                                            let _e1925 = select(_e1920, 0.0001f, _e1924);
                                                                                                            let _e1926 = (_e1879 - _e1915);
                                                                                                            let _e1936 = ((_e1246 * sqrt((_e1925 * (1f + ((_e1926 * _e1926) / ((_e1916 * _e1916) + (0.095f * _e1925))))))) / _e1879);
                                                                                                            let _e1937 = (7.5f * _e1654);
                                                                                                            let _e1939 = ((_e1659 - (_e467.y + (_e1090 * _e1829))) / _e1937);
                                                                                                            let _e1940 = floor(_e1939);
                                                                                                            let _e1941 = (_e1939 - _e1940);
                                                                                                            let _e1943 = ((2f * _e1941) - 0.5f);
                                                                                                            if (_e1943 != _e1943) {
                                                                                                                phi_5828_ = true;
                                                                                                            } else {
                                                                                                                phi_5828_ = (0f >= _e1943);
                                                                                                            }
                                                                                                            let _e1947 = phi_5828_;
                                                                                                            let _e1948 = select(_e1943, 0f, _e1947);
                                                                                                            if (_e1948 != _e1948) {
                                                                                                                phi_5843_ = true;
                                                                                                            } else {
                                                                                                                phi_5843_ = (1f <= _e1948);
                                                                                                            }
                                                                                                            let _e1952 = phi_5843_;
                                                                                                            let _e1953 = select(_e1948, 1f, _e1952);
                                                                                                            let _e1957 = ((_e1953 * _e1953) * (3f - (2f * _e1953)));
                                                                                                            let _e1961 = (_e1937 / ((_e1879 * sqrt(_e1879)) + _e252));
                                                                                                            let _e1963 = log((_e1879 / _e437));
                                                                                                            let _e1968 = ((_e1882 - (6.2831855f * floor((_e1882 * 0.15915494f)))) * 0.15915494f);
                                                                                                            if (_e1957 < 1f) {
                                                                                                                let _e1970 = (_e1940 * 0.618034f);
                                                                                                                let _e1977 = function_3((_e1963 + (2.7f * (_e1970 - floor(_e1970)))), _e1968, (_e1941 * _e1961), _e1936, _e415);
                                                                                                                phi_2329_ = ((1f - _e1957) * _e1977);
                                                                                                            } else {
                                                                                                                phi_2329_ = 0f;
                                                                                                            }
                                                                                                            let _e1980 = phi_2329_;
                                                                                                            if (_e1957 > 0f) {
                                                                                                                let _e1983 = ((_e1940 + 1f) * 0.618034f);
                                                                                                                let _e1990 = function_3((_e1963 + (2.7f * (_e1983 - floor(_e1983)))), _e1968, ((_e1941 - 1f) * _e1961), _e1936, _e415);
                                                                                                                phi_2347_ = (_e1980 + (_e1957 * _e1990));
                                                                                                            } else {
                                                                                                                phi_2347_ = _e1980;
                                                                                                            }
                                                                                                            let _e1994 = phi_2347_;
                                                                                                            let _e2000 = (_e1994 / sqrt((1f - ((2f * _e1957) * (1f - _e1957)))));
                                                                                                            let _e2003 = (_e1879 / (5.5f + (1.16f * _e437)));
                                                                                                            let _e2004 = (_e2003 * _e2003);
                                                                                                            let _e2005 = (_e2004 * _e2004);
                                                                                                            let _e2012 = (5f * (1f - (_e1879 / _e442)));
                                                                                                            if (_e2012 != _e2012) {
                                                                                                                phi_5876_ = true;
                                                                                                            } else {
                                                                                                                phi_5876_ = (0f >= _e2012);
                                                                                                            }
                                                                                                            let _e2016 = phi_5876_;
                                                                                                            let _e2017 = select(_e2012, 0f, _e2016);
                                                                                                            if (_e2017 != _e2017) {
                                                                                                                phi_5891_ = true;
                                                                                                            } else {
                                                                                                                phi_5891_ = (1f <= _e2017);
                                                                                                            }
                                                                                                            let _e2021 = phi_5891_;
                                                                                                            let _e2022 = select(_e2017, 1f, _e2021);
                                                                                                            let _e2035 = exp2((2.85f * _e2000));
                                                                                                            let _e2041 = function_4((((_e1878 * _e1442.z) * sqrt(sqrt(((((17.651384f * _e1900) * _e1900) * _e1900) * select(_e1905, 0f, _e1909))))) * (1.02f + (0.09f * _e2000))));
                                                                                                            let _e2042 = ((0.36f + ((1.51f * _e2035) / (1f + (0.095f * _e2035)))) * ((0.035f + (0.965f / (1f + (_e2005 * _e2005)))) * ((_e2022 * _e2022) * (3f - (2f * _e2022)))));
                                                                                                            let _e2050 = (1.15f * sqrt(_e1442.w));
                                                                                                            let _e2055 = ((1f - _e1845) * (1f - exp2((-1.442695f * (((_e1605 * _e1571) * (0.65f + (0.25f * _e1733))) / select(_e1889, 1f, (_e1889 > 1f)))))));
                                                                                                            phi_2413_ = vec4<f32>((_e1840 + (((_e2041.x * _e2042) * _e2050) * _e2055)), (_e1842 + (((_e2041.y * _e2042) * _e2050) * _e2055)), (_e1844 + (((_e2041.z * _e2042) * _e2050) * _e2055)), (_e1845 + _e2055));
                                                                                                        } else {
                                                                                                            phi_2413_ = _e1846;
                                                                                                        }
                                                                                                        let _e2065 = phi_2413_;
                                                                                                        phi_2414_ = _e2065;
                                                                                                    } else {
                                                                                                        phi_2414_ = _e1846;
                                                                                                    }
                                                                                                    let _e2067 = phi_2414_;
                                                                                                    let _e2075 = ((1f - _e2067.w) * (1f - exp2(((-1.442695f * (1f - _e1827)) * _e1735))));
                                                                                                    phi_2440_ = vec4<f32>((_e2067.x + (_e1784 * _e2075)), (_e2067.y + (_e1786 * _e2075)), (_e2067.z + (_e1788 * _e2075)), (_e2067.w + _e2075));
                                                                                                } else {
                                                                                                    phi_2440_ = _e1819;
                                                                                                }
                                                                                                let _e2088 = phi_2440_;
                                                                                                phi_2441_ = _e2088;
                                                                                            }
                                                                                            let _e2090 = phi_2441_;
                                                                                            phi_2442_ = _e2090;
                                                                                            phi_2443_ = _e1614;
                                                                                        }
                                                                                        let _e2092 = phi_2442_;
                                                                                        let _e2094 = phi_2443_;
                                                                                        phi_2444_ = _e2092;
                                                                                        phi_2445_ = _e1540;
                                                                                        phi_2446_ = _e2094;
                                                                                    }
                                                                                    let _e2096 = phi_2444_;
                                                                                    let _e2098 = phi_2445_;
                                                                                    let _e2100 = phi_2446_;
                                                                                    phi_2454_ = _e2096;
                                                                                    phi_2455_ = select(_e2100, true, _e2098);
                                                                                }
                                                                                let _e2103 = phi_2454_;
                                                                                let _e2105 = phi_2455_;
                                                                                phi_2459_ = _e2103;
                                                                                phi_2460_ = _e2105;
                                                                            }
                                                                            let _e2107 = phi_2459_;
                                                                            let _e2109 = phi_2460_;
                                                                            phi_2461_ = _e2107;
                                                                            phi_2462_ = _e1461;
                                                                            phi_2463_ = _e2109;
                                                                        }
                                                                        let _e2111 = phi_2461_;
                                                                        let _e2113 = phi_2462_;
                                                                        let _e2115 = phi_2463_;
                                                                        phi_2471_ = _e2111;
                                                                        phi_2472_ = select(_e2115, true, _e2113);
                                                                    }
                                                                    let _e2118 = phi_2471_;
                                                                    let _e2120 = phi_2472_;
                                                                    phi_2476_ = _e2118;
                                                                    phi_2477_ = _e2120;
                                                                }
                                                                let _e2122 = phi_2476_;
                                                                let _e2124 = phi_2477_;
                                                                phi_2478_ = _e2122;
                                                                phi_2479_ = _e1138;
                                                                phi_2480_ = _e2124;
                                                            }
                                                            let _e2126 = phi_2478_;
                                                            let _e2128 = phi_2479_;
                                                            let _e2130 = phi_2480_;
                                                            phi_2481_ = _e2126;
                                                            phi_2482_ = _e2128;
                                                            phi_2483_ = _e2130;
                                                        }
                                                        let _e2132 = phi_2481_;
                                                        let _e2134 = phi_2482_;
                                                        let _e2136 = phi_2483_;
                                                        phi_2484_ = _e2132;
                                                        phi_2485_ = _e2134;
                                                        phi_2486_ = _e2136;
                                                    }
                                                    let _e2138 = phi_2484_;
                                                    let _e2140 = phi_2485_;
                                                    let _e2142 = phi_2486_;
                                                    phi_2487_ = _e2138;
                                                    phi_2488_ = _e2140;
                                                    phi_2489_ = _e2142;
                                                }
                                                let _e2144 = phi_2487_;
                                                let _e2146 = phi_2488_;
                                                let _e2148 = phi_2489_;
                                                phi_2490_ = _e2144;
                                                phi_2491_ = _e2146;
                                                phi_2492_ = _e2148;
                                            }
                                            let _e2150 = phi_2490_;
                                            let _e2152 = phi_2491_;
                                            let _e2154 = phi_2492_;
                                            phi_2501_ = select(_e2150, _e886, vec4(select(_e2154, true, _e2152)));
                                        } else {
                                            phi_2501_ = _e886;
                                        }
                                        let _e2159 = phi_2501_;
                                        if _e894 {
                                            phi_2511_ = _e467;
                                        } else {
                                            phi_2511_ = vec2<f32>((_e467.x + _e1089), (_e467.y + _e1090));
                                        }
                                        let _e2166 = phi_2511_;
                                        phi_2512_ = _e2166;
                                        phi_2513_ = _e2159;
                                    } else {
                                        phi_2512_ = _e467;
                                        phi_2513_ = _e886;
                                    }
                                    let _e2168 = phi_2512_;
                                    let _e2170 = phi_2513_;
                                    if _e891 {
                                        phi_2538_ = vec4<f32>();
                                        phi_2539_ = u32();
                                        phi_2540_ = false;
                                        phi_2541_ = false;
                                    } else {
                                        let _e2171 = (_e648 <= 0f);
                                        if _e2171 {
                                            phi_2535_ = vec4<f32>();
                                            phi_2536_ = u32();
                                        } else {
                                            phi_2535_ = vec4<f32>((_e469.x + _e640), (_e469.y + _e641), (_e469.z + _e642), (_e469.w + _e643));
                                            phi_2536_ = (_e471 + 1u);
                                        }
                                        let _e2179 = phi_2535_;
                                        let _e2181 = phi_2536_;
                                        phi_2538_ = _e2179;
                                        phi_2539_ = _e2181;
                                        phi_2540_ = !(_e2171);
                                        phi_2541_ = _e2171;
                                    }
                                    let _e2184 = phi_2538_;
                                    let _e2186 = phi_2539_;
                                    let _e2188 = phi_2540_;
                                    let _e2190 = phi_2541_;
                                    phi_2542_ = _e2170;
                                    phi_2543_ = _e2168;
                                    phi_2546_ = _e2184;
                                    phi_2547_ = _e2186;
                                    phi_2549_ = _e2188;
                                    phi_2550_ = _e891;
                                    phi_2551_ = _e2190;
                                } else {
                                    phi_2542_ = vec4<f32>();
                                    phi_2543_ = vec2<f32>();
                                    phi_2546_ = vec4<f32>();
                                    phi_2547_ = u32();
                                    phi_2549_ = false;
                                    phi_2550_ = false;
                                    phi_2551_ = false;
                                }
                                let _e2192 = phi_2542_;
                                let _e2194 = phi_2543_;
                                let _e2196 = phi_2546_;
                                let _e2198 = phi_2547_;
                                let _e2200 = phi_2549_;
                                let _e2202 = phi_2550_;
                                let _e2204 = phi_2551_;
                                phi_2553_ = _e2192;
                                phi_2554_ = _e551;
                                phi_2555_ = _e553;
                                phi_2556_ = _e555;
                                phi_2557_ = _e557;
                                phi_2558_ = _e559;
                                phi_2559_ = _e648;
                                phi_2560_ = _e660;
                                phi_2561_ = _e661;
                                phi_2562_ = _e662;
                                phi_2563_ = _e663;
                                phi_2564_ = _e668;
                                phi_2565_ = _e669;
                                phi_2566_ = _e670;
                                phi_2567_ = _e671;
                                phi_2568_ = _e2194;
                                phi_2571_ = _e2196;
                                phi_2572_ = _e2198;
                                phi_2574_ = _e651;
                                phi_2575_ = _e888;
                                phi_2576_ = _e2200;
                                phi_2577_ = _e2202;
                                phi_2578_ = _e2204;
                                phi_2579_ = !(_e890);
                            } else {
                                phi_2553_ = vec4<f32>();
                                phi_2554_ = f32();
                                phi_2555_ = f32();
                                phi_2556_ = f32();
                                phi_2557_ = f32();
                                phi_2558_ = f32();
                                phi_2559_ = f32();
                                phi_2560_ = f32();
                                phi_2561_ = f32();
                                phi_2562_ = f32();
                                phi_2563_ = f32();
                                phi_2564_ = f32();
                                phi_2565_ = f32();
                                phi_2566_ = f32();
                                phi_2567_ = f32();
                                phi_2568_ = vec2<f32>();
                                phi_2571_ = vec4<f32>();
                                phi_2572_ = u32();
                                phi_2574_ = vec4<f32>();
                                phi_2575_ = vec4<f32>();
                                phi_2576_ = false;
                                phi_2577_ = false;
                                phi_2578_ = false;
                                phi_2579_ = false;
                            }
                            let _e2207 = phi_2553_;
                            let _e2209 = phi_2554_;
                            let _e2211 = phi_2555_;
                            let _e2213 = phi_2556_;
                            let _e2215 = phi_2557_;
                            let _e2217 = phi_2558_;
                            let _e2219 = phi_2559_;
                            let _e2221 = phi_2560_;
                            let _e2223 = phi_2561_;
                            let _e2225 = phi_2562_;
                            let _e2227 = phi_2563_;
                            let _e2229 = phi_2564_;
                            let _e2231 = phi_2565_;
                            let _e2233 = phi_2566_;
                            let _e2235 = phi_2567_;
                            let _e2237 = phi_2568_;
                            let _e2239 = phi_2571_;
                            let _e2241 = phi_2572_;
                            let _e2243 = phi_2574_;
                            let _e2245 = phi_2575_;
                            let _e2247 = phi_2576_;
                            let _e2249 = phi_2577_;
                            let _e2251 = phi_2578_;
                            let _e2253 = phi_2579_;
                            phi_2581_ = _e2207;
                            phi_2582_ = _e2209;
                            phi_2583_ = _e2211;
                            phi_2584_ = _e2213;
                            phi_2585_ = _e2215;
                            phi_2586_ = _e2217;
                            phi_2587_ = _e2219;
                            phi_2588_ = _e2221;
                            phi_2589_ = _e2223;
                            phi_2590_ = _e2225;
                            phi_2591_ = _e2227;
                            phi_2592_ = _e2229;
                            phi_2593_ = _e2231;
                            phi_2594_ = _e2233;
                            phi_2595_ = _e2235;
                            phi_2596_ = _e2237;
                            phi_552_ = _e2239;
                            phi_554_ = _e2241;
                            phi_558_ = _e2243;
                            phi_2598_ = _e2245;
                            phi_2599_ = _e2247;
                            phi_2600_ = _e2249;
                            phi_2601_ = _e2251;
                            phi_2603_ = _e2253;
                            phi_2604_ = !(_e505);
                        } else {
                            phi_2581_ = vec4<f32>();
                            phi_2582_ = f32();
                            phi_2583_ = f32();
                            phi_2584_ = f32();
                            phi_2585_ = f32();
                            phi_2586_ = f32();
                            phi_2587_ = f32();
                            phi_2588_ = f32();
                            phi_2589_ = f32();
                            phi_2590_ = f32();
                            phi_2591_ = f32();
                            phi_2592_ = f32();
                            phi_2593_ = f32();
                            phi_2594_ = f32();
                            phi_2595_ = f32();
                            phi_2596_ = vec2<f32>();
                            phi_552_ = vec4<f32>();
                            phi_554_ = u32();
                            phi_558_ = vec4<f32>();
                            phi_2598_ = vec4<f32>();
                            phi_2599_ = false;
                            phi_2600_ = false;
                            phi_2601_ = false;
                            phi_2603_ = false;
                            phi_2604_ = false;
                        }
                        let _e2256 = phi_2581_;
                        let _e2258 = phi_2582_;
                        let _e2260 = phi_2583_;
                        let _e2262 = phi_2584_;
                        let _e2264 = phi_2585_;
                        let _e2266 = phi_2586_;
                        let _e2268 = phi_2587_;
                        let _e2270 = phi_2588_;
                        let _e2272 = phi_2589_;
                        let _e2274 = phi_2590_;
                        let _e2276 = phi_2591_;
                        let _e2278 = phi_2592_;
                        let _e2280 = phi_2593_;
                        let _e2282 = phi_2594_;
                        let _e2284 = phi_2595_;
                        let _e2286 = phi_2596_;
                        let _e2288 = phi_552_;
                        let _e2290 = phi_554_;
                        let _e2292 = phi_558_;
                        let _e2294 = phi_2598_;
                        let _e2296 = phi_2599_;
                        let _e2298 = phi_2600_;
                        let _e2300 = phi_2601_;
                        let _e2302 = phi_2603_;
                        let _e2304 = phi_2604_;
                        continue;
                        continuing {
                            phi_548_ = _e2286;
                            phi_551_ = _e2288;
                            phi_553_ = _e2290;
                            phi_555_ = _e2256;
                            phi_557_ = _e2292;
                            phi_6406_ = false;
                            phi_5166_ = _e2304;
                            phi_5165_ = _e2302;
                            phi_5164_ = !(_e476);
                            phi_5163_ = _e2300;
                            phi_5162_ = _e2298;
                            phi_5160_ = _e2294;
                            phi_5159_ = _e2256;
                            phi_5158_ = _e2286;
                            phi_5156_ = _e2284;
                            phi_5155_ = _e2282;
                            phi_5154_ = _e2280;
                            phi_5153_ = _e2278;
                            phi_5152_ = _e2276;
                            phi_5151_ = _e2274;
                            phi_5150_ = _e2272;
                            phi_5149_ = _e2270;
                            phi_5148_ = _e2268;
                            phi_5147_ = _e2266;
                            phi_5146_ = _e2264;
                            phi_5145_ = _e2262;
                            phi_5144_ = _e2260;
                            phi_5143_ = _e2258;
                            break if !(_e2296);
                        }
                    }
                    let _e2308 = phi_6406_;
                    let _e2310 = phi_5166_;
                    let _e2312 = phi_5165_;
                    let _e2314 = phi_5164_;
                    let _e2316 = phi_5163_;
                    let _e2318 = phi_5162_;
                    let _e2320 = phi_5160_;
                    let _e2322 = phi_5159_;
                    let _e2324 = phi_5158_;
                    let _e2326 = phi_5156_;
                    let _e2328 = phi_5155_;
                    let _e2330 = phi_5154_;
                    let _e2332 = phi_5153_;
                    let _e2334 = phi_5152_;
                    let _e2336 = phi_5151_;
                    let _e2338 = phi_5150_;
                    let _e2340 = phi_5149_;
                    let _e2342 = phi_5148_;
                    let _e2344 = phi_5147_;
                    let _e2346 = phi_5146_;
                    let _e2348 = phi_5145_;
                    let _e2350 = phi_5144_;
                    let _e2352 = phi_5143_;
                    if _e2308 {
                        break;
                    }
                    if _e2318 {
                        phi_2609_ = type_15(_e2322, vec4<f32>(0f, 0f, 0f, -1f));
                    } else {
                        phi_2609_ = type_15();
                    }
                    let _e2355 = phi_2609_;
                    let _e2356 = select(_e2316, false, _e2318);
                    if _e2356 {
                        let _e2361 = local;
                        let _e2364 = (_e2361.x / (_e2361.x - _e2342));
                        let _e2378 = (_e2364 - ((_e2361.x + (_e2364 * (_e2350 + (_e2364 * (_e2340 + (_e2364 * _e2332)))))) / (_e2350 + (_e2364 * ((2f * _e2340) + ((3f * _e2364) * _e2332))))));
                        let _e2380 = select(_e2378, 0f, (_e2378 < 0f));
                        let _e2382 = select(_e2380, 1f, (_e2380 > 1f));
                        let _e2399 = local_1;
                        let _e2401 = (_e2399.y + ((_e2348 + ((_e2338 + (_e2330 * _e2382)) * _e2382)) * _e2382));
                        let _e2403 = local_2;
                        let _e2405 = (_e2403.z + ((_e2346 + ((_e2336 + (_e2328 * _e2382)) * _e2382)) * _e2382));
                        let _e2407 = local_3;
                        let _e2409 = (_e2407.w + ((_e2344 + ((_e2334 + (_e2326 * _e2382)) * _e2382)) * _e2382));
                        let _e2413 = global_1.member.member_1[3u];
                        let _e2416 = (0.11270166f * _e2382);
                        let _e2422 = (_e2361.x + ((_e2350 + ((_e2340 + (_e2332 * _e2416)) * _e2416)) * _e2416));
                        let _e2428 = (2f * _e384);
                        let _e2429 = (_e252 * _e373);
                        let _e2434 = (0.5f * _e2382);
                        let _e2440 = (_e2361.x + ((_e2350 + ((_e2340 + (_e2332 * _e2434)) * _e2434)) * _e2434));
                        let _e2451 = (0.88729835f * _e2382);
                        let _e2457 = (_e2361.x + ((_e2350 + ((_e2340 + (_e2332 * _e2451)) * _e2451)) * _e2451));
                        let _e2475 = ((_e2413 - _e2324.x) - ((((_e252 * (((_e2422 * (_e2428 - (_e2429 * _e2422))) / ((1f - (_e274 * _e2422)) * (1f - (_e275 * _e2422)))) + ((_e2457 * (_e2428 - (_e2429 * _e2457))) / ((1f - (_e274 * _e2457)) * (1f - (_e275 * _e2457)))))) * 5f) + ((_e252 * ((_e2440 * (_e2428 - (_e2429 * _e2440))) / ((1f - (_e274 * _e2440)) * (1f - (_e275 * _e2440))))) * 8f)) * ((_e2352 * _e2382) * 0.055555556f)));
                        let _e2476 = cos(_e2475);
                        let _e2477 = sin(_e2475);
                        let _e2484 = (1f / sqrt((((_e2401 * _e2401) + (_e2405 * _e2405)) + (_e2409 * _e2409))));
                        phi_2764_ = type_15(_e2322, vec4<f32>((((_e2476 * _e2401) - (_e2477 * _e2405)) * _e2484), (((_e2477 * _e2401) + (_e2476 * _e2405)) * _e2484), (_e2409 * _e2484), 0f));
                    } else {
                        phi_2764_ = _e2355;
                    }
                    let _e2497 = phi_2764_;
                    let _e2498 = select(_e2318, true, _e2356);
                    let _e2502 = select(select(select(_e2314, false, _e2318), false, _e2356), false, _e2498);
                    if _e2502 {
                        let _e2506 = local_4;
                        phi_2780_ = type_15(_e2506, vec4<f32>(0f, 0f, 0f, -2f));
                    } else {
                        phi_2780_ = type_15();
                    }
                    let _e2509 = phi_2780_;
                    let _e2510 = select(select(select(select(_e2312, false, _e2318), false, _e2356), false, _e2498), false, _e2502);
                    if _e2510 {
                        let _e2514 = local_5;
                        phi_2788_ = type_15(_e2514, _e2320);
                    } else {
                        phi_2788_ = _e2497;
                    }
                    let _e2517 = phi_2788_;
                    let _e2518 = select(select(_e2498, false, _e2502), true, _e2510);
                    let _e2520 = select(select(select(select(select(select(_e2310, false, _e2318), false, _e2356), false, _e2498), false, _e2502), false, _e2510), false, _e2518);
                    if _e2520 {
                        let _e2522 = local_6;
                        phi_2799_ = type_15(_e2522, vec4<f32>(0f, 0f, 0f, -1f));
                    } else {
                        phi_2799_ = _e2517;
                    }
                    let _e2525 = phi_2799_;
                    if select(_e2518, true, _e2520) {
                        phi_2804_ = _e2525;
                    } else {
                        phi_2804_ = _e2509;
                    }
                    let _e2528 = phi_2804_;
                    let _e2533 = vec2<i32>(bitcast<i32>(_e216.x), bitcast<i32>(_e216.y));
                    textureStore(global_2, _e2533, _e2528.member);
                    textureStore(global_3, _e2533, _e2528.member_1);
                }
            }
            break;
        }
    }
    return;
}

fn function_8() {
    var phi_5912_: bool;
    var phi_3485_: u32;
    var phi_3486_: f32;
    var phi_3487_: f32;
    var phi_3520_: bool;
    var phi_3532_: bool;
    var phi_3534_: vec2<f32>;
    var phi_3537_: vec4<f32>;
    var phi_3539_: u32;
    var phi_3541_: vec4<f32>;
    var phi_3543_: vec4<f32>;
    var phi_3591_: bool;
    var phi_3592_: bool;
    var phi_3593_: bool;
    var phi_3609_: bool;
    var phi_3610_: bool;
    var phi_5927_: bool;
    var phi_3634_: bool;
    var phi_5942_: bool;
    var phi_3640_: f32;
    var phi_3641_: f32;
    var phi_5957_: bool;
    var phi_5972_: bool;
    var phi_3806_: bool;
    var phi_3819_: bool;
    var phi_3820_: bool;
    var phi_5987_: bool;
    var phi_4039_: vec4<f32>;
    var phi_4040_: vec4<f32>;
    var phi_4041_: bool;
    var phi_4042_: vec4<f32>;
    var phi_4043_: vec4<f32>;
    var phi_4044_: bool;
    var phi_4048_: vec4<f32>;
    var phi_4049_: vec4<f32>;
    var phi_4050_: bool;
    var phi_4051_: vec4<f32>;
    var phi_4052_: vec4<f32>;
    var phi_4053_: bool;
    var phi_4062_: bool;
    var phi_6002_: bool;
    var phi_6017_: bool;
    var phi_4080_: bool;
    var phi_4082_: bool;
    var phi_4083_: bool;
    var phi_4084_: bool;
    var phi_4085_: bool;
    var phi_4106_: bool;
    var phi_4107_: bool;
    var phi_4108_: bool;
    var phi_4109_: bool;
    var phi_4176_: vec4<f32>;
    var phi_4177_: f32;
    var phi_6032_: bool;
    var phi_6047_: bool;
    var phi_4385_: f32;
    var phi_4395_: bool;
    var phi_4404_: bool;
    var phi_4405_: bool;
    var phi_6062_: bool;
    var phi_4422_: f32;
    var phi_4423_: f32;
    var phi_6092_: bool;
    var phi_4635_: vec4<f32>;
    var phi_4636_: vec4<f32>;
    var phi_6077_: bool;
    var phi_4535_: vec4<f32>;
    var phi_4637_: vec4<f32>;
    var phi_6107_: bool;
    var phi_6122_: bool;
    var phi_4744_: f32;
    var phi_4745_: f32;
    var phi_4746_: f32;
    var phi_6146_: bool;
    var phi_6161_: bool;
    var phi_6176_: bool;
    var phi_4796_: vec4<f32>;
    var phi_4797_: vec4<f32>;
    var phi_4798_: bool;
    var phi_4799_: vec4<f32>;
    var phi_4800_: bool;
    var phi_4804_: vec4<f32>;
    var phi_4805_: bool;
    var phi_4806_: vec4<f32>;
    var phi_4807_: bool;
    var phi_4808_: bool;
    var phi_4809_: vec4<f32>;
    var phi_4810_: bool;
    var phi_4811_: bool;
    var phi_4820_: vec4<f32>;
    var phi_4830_: vec2<f32>;
    var phi_4831_: vec2<f32>;
    var phi_4832_: vec4<f32>;
    var phi_4854_: vec4<f32>;
    var phi_4855_: u32;
    var phi_4857_: vec4<f32>;
    var phi_4858_: u32;
    var phi_4859_: bool;
    var phi_4860_: bool;
    var phi_4861_: vec4<f32>;
    var phi_4862_: vec2<f32>;
    var phi_4865_: vec4<f32>;
    var phi_4866_: u32;
    var phi_4868_: bool;
    var phi_4869_: bool;
    var phi_4870_: bool;
    var phi_4872_: vec4<f32>;
    var phi_4873_: f32;
    var phi_4874_: f32;
    var phi_4875_: f32;
    var phi_4876_: f32;
    var phi_4877_: f32;
    var phi_4878_: f32;
    var phi_4879_: f32;
    var phi_4880_: f32;
    var phi_4881_: f32;
    var phi_4882_: f32;
    var phi_4883_: f32;
    var phi_4884_: f32;
    var phi_4885_: f32;
    var phi_4886_: f32;
    var phi_4887_: vec2<f32>;
    var phi_4890_: vec4<f32>;
    var phi_4891_: u32;
    var phi_4893_: vec4<f32>;
    var phi_4894_: vec4<f32>;
    var phi_4895_: bool;
    var phi_4896_: bool;
    var phi_4897_: bool;
    var phi_4898_: bool;
    var phi_4900_: vec4<f32>;
    var phi_4901_: f32;
    var phi_4902_: f32;
    var phi_4903_: f32;
    var phi_4904_: f32;
    var phi_4905_: f32;
    var phi_4906_: f32;
    var phi_4907_: f32;
    var phi_4908_: f32;
    var phi_4909_: f32;
    var phi_4910_: f32;
    var phi_4911_: f32;
    var phi_4912_: f32;
    var phi_4913_: f32;
    var phi_4914_: f32;
    var phi_4915_: vec2<f32>;
    var phi_3538_: vec4<f32>;
    var phi_3540_: u32;
    var phi_3544_: vec4<f32>;
    var phi_4917_: vec4<f32>;
    var phi_4918_: bool;
    var phi_4919_: bool;
    var phi_4920_: bool;
    var phi_4922_: bool;
    var phi_4923_: bool;
    var local_7: bool;
    var local_8: vec4<f32>;
    var phi_4928_: type_15;
    var local_9: bool;
    var local_10: bool;
    var local_11: bool;
    var local_12: bool;
    var local_13: bool;
    var local_14: bool;
    var local_15: bool;
    var local_16: bool;
    var local_17: vec4<f32>;
    var local_18: f32;
    var local_19: f32;
    var local_20: f32;
    var local_21: f32;
    var local_22: f32;
    var local_23: f32;
    var local_24: f32;
    var local_25: f32;
    var local_26: f32;
    var local_27: f32;
    var local_28: f32;
    var local_29: f32;
    var local_30: f32;
    var local_31: f32;
    var local_32: f32;
    var local_33: f32;
    var local_34: vec4<f32>;
    var local_35: vec4<f32>;
    var local_36: vec4<f32>;
    var local_37: vec2<f32>;
    var local_38: f32;
    var local_39: f32;
    var local_40: f32;
    var local_41: f32;
    var local_42: f32;
    var local_43: f32;
    var local_44: f32;
    var local_45: f32;
    var local_46: f32;
    var local_47: f32;
    var local_48: vec4<f32>;
    var phi_5083_: type_15;
    var local_49: bool;
    var local_50: vec4<f32>;
    var phi_5099_: type_15;
    var local_51: vec4<f32>;
    var local_52: vec4<f32>;
    var phi_5107_: type_15;
    var local_53: vec4<f32>;
    var phi_5118_: type_15;
    var phi_5123_: type_15;

    let _e215 = global;
    let _e217 = f32(_e215.x);
    let _e219 = f32(_e215.y);
    let _e223 = global_1.member.member[0u];
    if (_e217 >= _e223) {
    } else {
        let _e228 = global_1.member.member[1u];
        if (_e219 >= _e228) {
        } else {
            let _e235 = global_1.member.member_4[2u];
            let _e240 = global_1.member.member_4[3u];
            let _e246 = (((2f * ((_e217 + 0.5f) + _e235)) - _e223) / _e228);
            let _e247 = ((_e228 - (2f * ((_e219 + 0.5f) + _e240))) / _e228);
            let _e251 = global_1.member.member_1[0u];
            let _e255 = global_1.member.member_1[1u];
            let _e259 = global_1.member.member_1[2u];
            let _e260 = sin(_e259);
            let _e261 = cos(_e259);
            let _e264 = select(_e261, 0f, (abs(_e261) < 0.0000001f));
            let _e265 = (_e251 * _e251);
            let _e266 = (1f - _e265);
            if (_e266 != _e266) {
                phi_5912_ = true;
            } else {
                phi_5912_ = (0f >= _e266);
            }
            let _e270 = phi_5912_;
            let _e272 = sqrt(select(_e266, 0f, _e270));
            let _e273 = (1f + _e272);
            let _e274 = (1f - _e272);
            let _e277 = ((_e255 - _e273) * (_e255 - _e274));
            let _e278 = (_e255 * _e255);
            let _e281 = (_e278 + ((_e265 * _e264) * _e264));
            let _e282 = (_e278 + _e265);
            let _e287 = ((_e282 * _e282) - (((_e265 * _e277) * _e260) * _e260));
            let _e291 = global_1.member.member_5[0u];
            let _e296 = global_1.member.member_5[1u];
            let _e302 = global_1.member.member[2u];
            let _e303 = (((_e246 * _e291) - (_e247 * _e296)) * _e302);
            let _e307 = (((_e246 * _e296) + (_e247 * _e291)) * _e302);
            let _e313 = (1f / sqrt(((1f + (_e303 * _e303)) + (_e307 * _e307))));
            let _e317 = global_1.member.member_2[1u];
            let _e318 = cos(_e317);
            let _e319 = sin(_e317);
            let _e323 = global_1.member.member_2[0u];
            let _e324 = cos(_e323);
            let _e325 = sin(_e323);
            let _e327 = (_e318 - (_e307 * _e319));
            let _e331 = (((_e303 * _e325) - (_e327 * _e324)) * _e313);
            let _e339 = (((_e303 * _e324) + (_e327 * _e325)) * _e313);
            let _e343 = global_1.member.member_2[2u];
            let _e347 = global_1.member.member_2[3u];
            let _e353 = (1f / sqrt(((1f - (_e343 * _e343)) - (_e347 * _e347))));
            let _e356 = ((_e347 * _e331) + (_e343 * _e339));
            let _e361 = (_e353 * (1f - ((_e353 * _e356) / (_e353 + 1f))));
            let _e366 = (-((-((_e319 + (_e307 * _e318))) * _e313)) * sqrt(_e281));
            let _e371 = (((_e361 * _e343) - _e339) * sqrt((_e287 / _e281)));
            let _e372 = (_e260 * _e371);
            let _e373 = (_e277 * _e281);
            let _e379 = (2f * _e251);
            let _e383 = (((sqrt((_e373 / _e287)) * _e353) * (1f - _e356)) + (((_e379 * _e255) * _e372) / _e287));
            let _e384 = (_e251 * _e383);
            let _e385 = (_e366 * _e366);
            let _e388 = (_e384 * _e384);
            let _e391 = (_e385 + ((_e264 * _e264) * ((_e371 * _e371) - _e388)));
            let _e393 = (_e371 - (_e384 * _e260));
            let _e395 = (_e391 + (_e372 * _e372));
            let _e398 = (3f * (_e385 + (_e393 * _e393)));
            let _e400 = ((2f * _e265) * _e391);
            let _e414 = global_1.member.member_4[1u];
            if (_e414 < 0.5f) {
                phi_3485_ = 96u;
                phi_3486_ = 0.48f;
                phi_3487_ = 0.3f;
            } else {
                let _e416 = (_e414 < 1.5f);
                phi_3485_ = select(320u, 160u, _e416);
                phi_3486_ = select(0.17f, 0.32f, _e416);
                phi_3487_ = select(0.1f, 0.19f, _e416);
            }
            let _e421 = phi_3485_;
            let _e423 = phi_3486_;
            let _e425 = phi_3487_;
            let _e426 = (2f * _e388);
            let _e431 = (_e425 / sqrt(((_e395 + _e426) + (_e383 * _e383))));
            let _e432 = (1f / _e273);
            let _e436 = global_1.member.member_3[0u];
            let _e437 = (1f / _e436);
            let _e441 = global_1.member.member_3[1u];
            let _e442 = (1f / _e441);
            let _e443 = (_e388 - _e395);
            let _e448 = (_e432 * (_e443 + (_e432 * (_e398 - (_e400 * _e432)))));
            let _e452 = global_1.member.member_3[3u];
            if (_e452 > 0.5f) {
                phi_3520_ = (_e452 < 2.5f);
            } else {
                phi_3520_ = false;
            }
            let _e456 = phi_3520_;
            if (_e452 > 2.5f) {
                let _e461 = global_1.member.member_5[2u];
                phi_3532_ = (_e461 > 0f);
            } else {
                phi_3532_ = false;
            }
            let _e464 = phi_3532_;
            phi_3534_ = vec2<f32>(0f, 0f);
            phi_3537_ = vec4<f32>(((((_e361 * _e347) - _e331) * sqrt(_e373)) / _e278), (-(_e264) * _e366), -(_e371), (_e260 * _e366));
            phi_3539_ = 0u;
            phi_3541_ = vec4<f32>(0f, 0f, 0f, 0f);
            phi_3543_ = vec4<f32>((1f / _e255), _e260, 0f, _e264);
            loop {
                let _e466 = phi_3534_;
                let _e468 = phi_3537_;
                let _e470 = phi_3539_;
                let _e472 = phi_3541_;
                let _e474 = phi_3543_;
                local_17 = _e474;
                local_34 = _e474;
                local_35 = _e474;
                local_36 = _e474;
                local_50 = _e472;
                local_51 = _e472;
                local_53 = _e472;
                let _e475 = (_e470 < _e421);
                if _e475 {
                    let _e476 = -(_e395);
                    let _e480 = (_e476 - ((_e426 * _e474.w) * _e474.w));
                    let _e486 = (_e474.x * (_e443 + (_e474.x * (_e398 - (_e400 * _e474.x)))));
                    let _e488 = (_e480 * _e474.y);
                    let _e490 = (_e480 * _e474.z);
                    let _e492 = ((_e480 + _e388) * _e474.w);
                    if (_e474.x >= _e437) {
                        if (_e468.x >= 0f) {
                            if (_e486 >= 0f) {
                                phi_3591_ = (_e448 < 0f);
                            } else {
                                phi_3591_ = true;
                            }
                            let _e500 = phi_3591_;
                            phi_3592_ = _e500;
                        } else {
                            phi_3592_ = true;
                        }
                        let _e502 = phi_3592_;
                        phi_3593_ = _e502;
                    } else {
                        phi_3593_ = true;
                    }
                    let _e504 = phi_3593_;
                    if _e504 {
                        if _e456 {
                            if (_e472.x == 0f) {
                                phi_3609_ = true;
                            } else {
                                phi_3609_ = (_e452 > 1.5f);
                            }
                            let _e509 = phi_3609_;
                            phi_3610_ = _e509;
                        } else {
                            phi_3610_ = false;
                        }
                        let _e511 = phi_3610_;
                        let _e512 = (_e432 - _e474.x);
                        if (_e512 != _e512) {
                            phi_5927_ = true;
                        } else {
                            phi_5927_ = (0.000005f >= _e512);
                        }
                        let _e516 = phi_5927_;
                        let _e517 = select(_e512, 0.000005f, _e516);
                        if select(_e464, true, _e511) {
                            if (_e474.x >= _e442) {
                                phi_3634_ = true;
                            } else {
                                phi_3634_ = (_e468.x > 0f);
                            }
                            let _e523 = phi_3634_;
                            if _e523 {
                                if (_e517 != _e517) {
                                    phi_5942_ = true;
                                } else {
                                    phi_5942_ = (_e474.x <= _e517);
                                }
                                let _e527 = phi_5942_;
                                phi_3640_ = select(_e517, _e474.x, _e527);
                            } else {
                                phi_3640_ = _e517;
                            }
                            let _e530 = phi_3640_;
                            phi_3641_ = _e530;
                        } else {
                            phi_3641_ = _e517;
                        }
                        let _e532 = phi_3641_;
                        let _e538 = (abs(_e468.x) + ((0.5f * _e431) * abs(_e486)));
                        if (_e538 != _e538) {
                            phi_5957_ = true;
                        } else {
                            phi_5957_ = (0.000000000001f >= _e538);
                        }
                        let _e543 = phi_5957_;
                        let _e545 = ((_e423 * _e532) / select(_e538, 0.000000000001f, _e543));
                        if (_e431 != _e431) {
                            phi_5972_ = true;
                        } else {
                            phi_5972_ = (_e545 <= _e431);
                        }
                        let _e549 = phi_5972_;
                        let _e550 = select(_e431, _e545, _e549);
                        let _e551 = (_e550 * _e550);
                        let _e552 = (_e468.x * _e550);
                        let _e554 = (_e468.y * _e550);
                        let _e556 = (_e468.z * _e550);
                        let _e558 = (_e468.w * _e550);
                        let _e567 = (0.125f * _e551);
                        let _e572 = ((_e474.x + (_e552 * 0.5f)) + (_e486 * _e567));
                        let _e575 = ((_e474.w + (_e558 * 0.5f)) + (_e492 * _e567));
                        let _e578 = (_e476 - ((_e426 * _e575) * _e575));
                        let _e583 = (_e572 * (_e443 + (_e572 * (_e398 - (_e400 * _e572)))));
                        let _e584 = (_e578 * ((_e474.y + (_e554 * 0.5f)) + (_e488 * _e567)));
                        let _e585 = (_e578 * ((_e474.z + (_e556 * 0.5f)) + (_e490 * _e567)));
                        let _e587 = ((_e578 + _e388) * _e575);
                        let _e592 = (0.5f * _e551);
                        let _e597 = ((_e474.x + _e552) + (_e583 * _e592));
                        let _e600 = ((_e474.w + _e558) + (_e587 * _e592));
                        let _e603 = (_e476 - ((_e426 * _e600) * _e600));
                        let _e621 = (_e551 * 0.16666667f);
                        let _e622 = ((_e486 + (_e583 * 2f)) * _e621);
                        let _e623 = ((_e488 + (_e584 * 2f)) * _e621);
                        let _e624 = ((_e490 + (_e585 * 2f)) * _e621);
                        let _e625 = ((_e492 + (_e587 * 2f)) * _e621);
                        let _e638 = (_e550 * 0.16666667f);
                        let _e639 = (((_e486 + (_e583 * 4f)) + (_e597 * (_e443 + (_e597 * (_e398 - (_e400 * _e597)))))) * _e638);
                        let _e640 = (((_e488 + (_e584 * 4f)) + (_e603 * ((_e474.y + _e554) + (_e584 * _e592)))) * _e638);
                        let _e641 = (((_e490 + (_e585 * 4f)) + (_e603 * ((_e474.z + _e556) + (_e585 * _e592)))) * _e638);
                        let _e642 = (((_e492 + (_e587 * 4f)) + ((_e603 + _e388) * _e600)) * _e638);
                        let _e643 = (_e552 + _e622);
                        let _e646 = (_e558 + _e625);
                        let _e647 = (_e474.x + _e643);
                        let _e648 = (_e474.w + _e646);
                        let _e650 = (_e474 + vec4<f32>(_e643, (_e554 + _e623), (_e556 + _e624), _e646));
                        let _e655 = (_e639 * _e550);
                        let _e656 = (_e640 * _e550);
                        let _e657 = (_e641 * _e550);
                        let _e658 = (_e642 * _e550);
                        let _e659 = ((_e622 * 3f) - _e655);
                        let _e660 = ((_e623 * 3f) - _e656);
                        let _e661 = ((_e624 * 3f) - _e657);
                        let _e662 = ((_e625 * 3f) - _e658);
                        let _e667 = (_e655 - (_e622 * 2f));
                        let _e668 = (_e656 - (_e623 * 2f));
                        let _e669 = (_e657 - (_e624 * 2f));
                        let _e670 = (_e658 - (_e625 * 2f));
                        if _e511 {
                            if (_e474.w > 0f) {
                                phi_3806_ = (_e648 > 0f);
                            } else {
                                phi_3806_ = true;
                            }
                            let _e675 = phi_3806_;
                            if _e675 {
                                if (_e474.w < 0f) {
                                    phi_3819_ = (_e648 >= 0f);
                                } else {
                                    phi_3819_ = false;
                                }
                                let _e679 = phi_3819_;
                                phi_3820_ = _e679;
                            } else {
                                phi_3820_ = true;
                            }
                            let _e681 = phi_3820_;
                            if _e681 {
                                let _e683 = (_e474.w / (_e474.w - _e648));
                                let _e697 = (_e683 - ((_e474.w + (_e683 * (_e558 + (_e683 * (_e662 + (_e683 * _e670)))))) / (_e558 + (_e683 * ((2f * _e662) + ((3f * _e683) * _e670))))));
                                let _e699 = select(_e697, 0f, (_e697 < 0f));
                                let _e701 = select(_e699, 1f, (_e699 > 1f));
                                let _e717 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e701)) * _e701)) * _e701));
                                if (_e717 >= _e442) {
                                    if (_e717 <= _e437) {
                                        let _e724 = (0.11270166f * _e701);
                                        let _e735 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e724)) * _e724)) * _e724));
                                        let _e742 = (2f * _e383);
                                        let _e743 = (_e251 * _e372);
                                        let _e747 = ((_e735 * (_e742 - (_e743 * _e735))) / ((1f - (_e273 * _e735)) * (1f - (_e274 * _e735))));
                                        let _e748 = (_e251 * (_e474.w + ((_e558 + ((_e662 + (_e670 * _e724)) * _e724)) * _e724)));
                                        let _e758 = (0.5f * _e701);
                                        let _e769 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e758)) * _e758)) * _e758));
                                        let _e779 = ((_e769 * (_e742 - (_e743 * _e769))) / ((1f - (_e273 * _e769)) * (1f - (_e274 * _e769))));
                                        let _e780 = (_e251 * (_e474.w + ((_e558 + ((_e662 + (_e670 * _e758)) * _e758)) * _e758)));
                                        let _e791 = (0.88729835f * _e701);
                                        let _e802 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e791)) * _e791)) * _e791));
                                        let _e812 = ((_e802 * (_e742 - (_e743 * _e802))) / ((1f - (_e273 * _e802)) * (1f - (_e274 * _e802))));
                                        let _e813 = (_e251 * (_e474.w + ((_e558 + ((_e662 + (_e670 * _e791)) * _e791)) * _e791)));
                                        let _e833 = ((_e550 * _e701) * 0.055555556f);
                                        let _e841 = global_1.member.member_1[3u];
                                        let _e846 = (_e717 * sqrt(_e717));
                                        let _e850 = ((1f - (3f * _e717)) + (_e379 * _e846));
                                        if (_e850 != _e850) {
                                            phi_5987_ = true;
                                        } else {
                                            phi_5987_ = (0f >= _e850);
                                        }
                                        let _e854 = phi_5987_;
                                        let _e862 = vec4<f32>((1f / _e717), ((_e841 + atan2((_e474.z + ((_e556 + ((_e661 + (_e669 * _e701)) * _e701)) * _e701)), (_e474.y + ((_e554 + ((_e660 + (_e668 * _e701)) * _e701)) * _e701)))) - (_e466.x + ((((_e251 * (_e747 + _e812)) * 5f) + ((_e251 * _e779) * 8f)) * _e833))), (sqrt(select(_e850, 0f, _e854)) / (_e383 + ((_e384 - _e372) * _e846))), (_e466.y + ((((((_e383 * ((1f / (_e735 * _e735)) + (_e748 * _e748))) + ((2f / _e735) * (_e383 + _e747))) + ((_e383 * ((1f / (_e802 * _e802)) + (_e813 * _e813))) + ((2f / _e802) * (_e383 + _e812)))) * 5f) + (((_e383 * ((1f / (_e769 * _e769)) + (_e780 * _e780))) + ((2f / _e769) * (_e383 + _e779))) * 8f)) * _e833)));
                                        phi_4039_ = _e862;
                                        phi_4040_ = _e862;
                                        phi_4041_ = (_e472.x <= 0f);
                                    } else {
                                        phi_4039_ = vec4<f32>();
                                        phi_4040_ = _e472;
                                        phi_4041_ = true;
                                    }
                                    let _e867 = phi_4039_;
                                    let _e869 = phi_4040_;
                                    let _e871 = phi_4041_;
                                    phi_4042_ = _e867;
                                    phi_4043_ = _e869;
                                    phi_4044_ = _e871;
                                } else {
                                    phi_4042_ = vec4<f32>();
                                    phi_4043_ = _e472;
                                    phi_4044_ = true;
                                }
                                let _e873 = phi_4042_;
                                let _e875 = phi_4043_;
                                let _e877 = phi_4044_;
                                phi_4048_ = _e875;
                                phi_4049_ = _e873;
                                phi_4050_ = _e877;
                            } else {
                                phi_4048_ = _e472;
                                phi_4049_ = vec4<f32>();
                                phi_4050_ = true;
                            }
                            let _e879 = phi_4048_;
                            let _e881 = phi_4049_;
                            let _e883 = phi_4050_;
                            phi_4051_ = _e879;
                            phi_4052_ = _e881;
                            phi_4053_ = _e883;
                        } else {
                            phi_4051_ = _e472;
                            phi_4052_ = vec4<f32>();
                            phi_4053_ = true;
                        }
                        let _e885 = phi_4051_;
                        let _e887 = phi_4052_;
                        let _e889 = phi_4053_;
                        if _e889 {
                            let _e890 = (_e647 >= _e432);
                            if _e890 {
                                phi_4062_ = true;
                            } else {
                                phi_4062_ = (_e647 <= 0f);
                            }
                            let _e893 = phi_4062_;
                            if _e464 {
                                if (_e885.w < 1f) {
                                    let _e896 = (_e474.x != _e474.x);
                                    if _e896 {
                                        phi_6002_ = true;
                                    } else {
                                        phi_6002_ = (_e647 >= _e474.x);
                                    }
                                    let _e899 = phi_6002_;
                                    let _e901 = (select(_e474.x, _e647, _e899) > _e442);
                                    if _e901 {
                                        if _e896 {
                                            phi_6017_ = true;
                                        } else {
                                            phi_6017_ = (_e647 <= _e474.x);
                                        }
                                        let _e904 = phi_6017_;
                                        phi_4080_ = (select(_e474.x, _e647, _e904) < _e437);
                                    } else {
                                        phi_4080_ = bool();
                                    }
                                    let _e908 = phi_4080_;
                                    phi_4082_ = _e908;
                                    phi_4083_ = !(_e901);
                                } else {
                                    phi_4082_ = bool();
                                    phi_4083_ = true;
                                }
                                let _e911 = phi_4082_;
                                let _e913 = phi_4083_;
                                phi_4084_ = _e911;
                                phi_4085_ = _e913;
                            } else {
                                phi_4084_ = bool();
                                phi_4085_ = true;
                            }
                            let _e915 = phi_4084_;
                            let _e917 = phi_4085_;
                            let _e918 = select(_e915, false, _e917);
                            if _e918 {
                                phi_4109_ = true;
                            } else {
                                if _e893 {
                                    phi_4108_ = false;
                                } else {
                                    if _e511 {
                                        phi_4107_ = true;
                                    } else {
                                        if _e464 {
                                            phi_4106_ = true;
                                        } else {
                                            phi_4106_ = (_e251 != 0f);
                                        }
                                        let _e921 = phi_4106_;
                                        phi_4107_ = _e921;
                                    }
                                    let _e923 = phi_4107_;
                                    phi_4108_ = _e923;
                                }
                                let _e925 = phi_4108_;
                                phi_4109_ = _e925;
                            }
                            let _e927 = phi_4109_;
                            if _e927 {
                                if _e893 {
                                    let _e929 = select(_e437, _e442, (_e647 <= 0f));
                                    let _e930 = (_e474.x - _e929);
                                    let _e933 = (_e930 / (_e930 - (_e647 - _e929)));
                                    let _e947 = (_e933 - ((_e930 + (_e933 * (_e552 + (_e933 * (_e659 + (_e933 * _e667)))))) / (_e552 + (_e933 * ((2f * _e659) + ((3f * _e933) * _e667))))));
                                    let _e949 = select(_e947, 0f, (_e947 < 0f));
                                    let _e951 = select(_e949, 1f, (_e949 > 1f));
                                    phi_4176_ = (_e474 + vec4<f32>(((_e552 + ((_e659 + (_e667 * _e951)) * _e951)) * _e951), ((_e554 + ((_e660 + (_e668 * _e951)) * _e951)) * _e951), ((_e556 + ((_e661 + (_e669 * _e951)) * _e951)) * _e951), ((_e558 + ((_e662 + (_e670 * _e951)) * _e951)) * _e951)));
                                    phi_4177_ = _e951;
                                } else {
                                    phi_4176_ = _e650;
                                    phi_4177_ = 1f;
                                }
                                let _e975 = phi_4176_;
                                let _e977 = phi_4177_;
                                let _e978 = (0.11270166f * _e977);
                                let _e989 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e978)) * _e978)) * _e978));
                                let _e996 = (2f * _e383);
                                let _e997 = (_e251 * _e372);
                                let _e1001 = ((_e989 * (_e996 - (_e997 * _e989))) / ((1f - (_e273 * _e989)) * (1f - (_e274 * _e989))));
                                let _e1002 = (_e251 * (_e474.w + ((_e558 + ((_e662 + (_e670 * _e978)) * _e978)) * _e978)));
                                let _e1012 = (0.5f * _e977);
                                let _e1023 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e1012)) * _e1012)) * _e1012));
                                let _e1033 = ((_e1023 * (_e996 - (_e997 * _e1023))) / ((1f - (_e273 * _e1023)) * (1f - (_e274 * _e1023))));
                                let _e1034 = (_e251 * (_e474.w + ((_e558 + ((_e662 + (_e670 * _e1012)) * _e1012)) * _e1012)));
                                let _e1045 = (0.88729835f * _e977);
                                let _e1056 = (_e474.x + ((_e552 + ((_e659 + (_e667 * _e1045)) * _e1045)) * _e1045));
                                let _e1066 = ((_e1056 * (_e996 - (_e997 * _e1056))) / ((1f - (_e273 * _e1056)) * (1f - (_e274 * _e1056))));
                                let _e1067 = (_e251 * (_e474.w + ((_e558 + ((_e662 + (_e670 * _e1045)) * _e1045)) * _e1045)));
                                let _e1086 = (_e550 * _e977);
                                let _e1087 = (_e1086 * 0.055555556f);
                                let _e1088 = ((((_e251 * (_e1001 + _e1066)) * 5f) + ((_e251 * _e1033) * 8f)) * _e1087);
                                let _e1089 = ((((((_e383 * ((1f / (_e989 * _e989)) + (_e1002 * _e1002))) + ((2f / _e989) * (_e383 + _e1001))) + ((_e383 * ((1f / (_e1056 * _e1056)) + (_e1067 * _e1067))) + ((2f / _e1056) * (_e383 + _e1066)))) * 5f) + (((_e383 * ((1f / (_e1023 * _e1023)) + (_e1034 * _e1034))) + ((2f / _e1023) * (_e383 + _e1033))) * 8f)) * _e1087);
                                if _e918 {
                                    let _e1095 = global_1.member.member_5[3u];
                                    let _e1098 = (_e474.w != _e474.w);
                                    if _e1098 {
                                        phi_6032_ = true;
                                    } else {
                                        phi_6032_ = (_e975.w <= _e474.w);
                                    }
                                    let _e1101 = phi_6032_;
                                    if (select(_e474.w, _e975.w, _e1101) >= (4.8f * _e1095)) {
                                        phi_4809_ = vec4<f32>();
                                        phi_4810_ = true;
                                        phi_4811_ = false;
                                    } else {
                                        if _e1098 {
                                            phi_6047_ = true;
                                        } else {
                                            phi_6047_ = (_e975.w >= _e474.w);
                                        }
                                        let _e1106 = phi_6047_;
                                        if (select(_e474.w, _e975.w, _e1106) <= (_e1095 * -4.8f)) {
                                            phi_4806_ = vec4<f32>();
                                            phi_4807_ = true;
                                            phi_4808_ = false;
                                        } else {
                                            let _e1111 = (_e885.w >= 0.99999f);
                                            if _e1111 {
                                                phi_4804_ = vec4<f32>();
                                                phi_4805_ = false;
                                            } else {
                                                let _e1112 = (_e474.w / _e1095);
                                                let _e1113 = (_e975.w / _e1095);
                                                let _e1115 = select(_e1112, -4f, (_e1112 < -4f));
                                                let _e1117 = select(_e1115, 4f, (_e1115 > 4f));
                                                let _e1119 = select(_e1113, -4f, (_e1113 < -4f));
                                                let _e1121 = select(_e1119, 4f, (_e1119 > 4f));
                                                let _e1122 = function_6(_e1117, _e1121, 0.55f);
                                                let _e1125 = (_e1113 - _e1112);
                                                let _e1128 = abs(_e1125);
                                                let _e1129 = (_e1128 < 0.000001f);
                                                if _e1129 {
                                                    phi_4385_ = 1f;
                                                } else {
                                                    phi_4385_ = (abs((_e1121 - _e1117)) / _e1128);
                                                }
                                                let _e1132 = phi_4385_;
                                                if (_e1112 > 0f) {
                                                    phi_4395_ = (_e1113 > 0f);
                                                } else {
                                                    phi_4395_ = true;
                                                }
                                                let _e1137 = phi_4395_;
                                                if _e1137 {
                                                    if (_e1112 < 0f) {
                                                        phi_4404_ = (_e1113 >= 0f);
                                                    } else {
                                                        phi_4404_ = false;
                                                    }
                                                    let _e1141 = phi_4404_;
                                                    phi_4405_ = _e1141;
                                                } else {
                                                    phi_4405_ = true;
                                                }
                                                let _e1143 = phi_4405_;
                                                if _e1143 {
                                                    phi_4423_ = (-(_e1112) / _e1125);
                                                } else {
                                                    if _e1129 {
                                                        phi_4422_ = 0.5f;
                                                    } else {
                                                        if (_e1122.x != _e1122.x) {
                                                            phi_6062_ = true;
                                                        } else {
                                                            phi_6062_ = (0.000001f >= _e1122.x);
                                                        }
                                                        let _e1150 = phi_6062_;
                                                        phi_4422_ = (((_e1117 - _e1112) / _e1125) + ((_e1132 * _e1122.y) / select(_e1122.x, 0.000001f, _e1150)));
                                                    }
                                                    let _e1155 = phi_4422_;
                                                    phi_4423_ = _e1155;
                                                }
                                                let _e1159 = phi_4423_;
                                                let _e1169 = (_e474.x + ((_e975.x - _e474.x) * _e1159));
                                                if (_e1169 <= _e442) {
                                                    phi_4799_ = vec4<f32>();
                                                    phi_4800_ = true;
                                                } else {
                                                    if (_e1169 >= _e437) {
                                                        phi_4797_ = vec4<f32>();
                                                        phi_4798_ = true;
                                                    } else {
                                                        let _e1174 = (_e1122.x <= 0f);
                                                        if _e1174 {
                                                            phi_4796_ = vec4<f32>();
                                                        } else {
                                                            let _e1175 = (1f / _e1169);
                                                            if (_e1175 < 8f) {
                                                                if (_e1175 < 4f) {
                                                                    let _e1320 = global_1.member.member_6[0u];
                                                                    let _e1324 = global_1.member.member_6[1u];
                                                                    let _e1326 = ((_e1175 - 2f) * 0.5f);
                                                                    if (_e1326 != _e1326) {
                                                                        phi_6077_ = true;
                                                                    } else {
                                                                        phi_6077_ = (0f >= _e1326);
                                                                    }
                                                                    let _e1330 = phi_6077_;
                                                                    let _e1331 = select(_e1326, 0f, _e1330);
                                                                    let _e1332 = (1f - _e1331);
                                                                    phi_4535_ = vec4<f32>(((_e1320.x * _e1332) + (_e1324.x * _e1331)), ((_e1320.y * _e1332) + (_e1324.y * _e1331)), ((_e1320.z * _e1332) + (_e1324.z * _e1331)), ((_e1320.w * _e1332) + (_e1324.w * _e1331)));
                                                                } else {
                                                                    let _e1288 = global_1.member.member_6[1u];
                                                                    let _e1292 = global_1.member.member_6[2u];
                                                                    let _e1294 = ((_e1175 - 4f) * 0.25f);
                                                                    let _e1295 = (1f - _e1294);
                                                                    phi_4535_ = vec4<f32>(((_e1288.x * _e1295) + (_e1292.x * _e1294)), ((_e1288.y * _e1295) + (_e1292.y * _e1294)), ((_e1288.z * _e1295) + (_e1292.z * _e1294)), ((_e1288.w * _e1295) + (_e1292.w * _e1294)));
                                                                }
                                                                let _e1355 = phi_4535_;
                                                                phi_4637_ = _e1355;
                                                            } else {
                                                                if (_e1175 < 16f) {
                                                                    let _e1253 = global_1.member.member_6[2u];
                                                                    let _e1257 = global_1.member.member_6[3u];
                                                                    let _e1259 = ((_e1175 - 8f) * 0.125f);
                                                                    let _e1260 = (1f - _e1259);
                                                                    phi_4636_ = vec4<f32>(((_e1253.x * _e1260) + (_e1257.x * _e1259)), ((_e1253.y * _e1260) + (_e1257.y * _e1259)), ((_e1253.z * _e1260) + (_e1257.z * _e1259)), ((_e1253.w * _e1260) + (_e1257.w * _e1259)));
                                                                } else {
                                                                    if (_e1175 < 32f) {
                                                                        let _e1219 = global_1.member.member_6[3u];
                                                                        let _e1223 = global_1.member.member_6[4u];
                                                                        let _e1225 = ((_e1175 - 16f) * 0.0625f);
                                                                        let _e1226 = (1f - _e1225);
                                                                        phi_4635_ = vec4<f32>(((_e1219.x * _e1226) + (_e1223.x * _e1225)), ((_e1219.y * _e1226) + (_e1223.y * _e1225)), ((_e1219.z * _e1226) + (_e1223.z * _e1225)), ((_e1219.w * _e1226) + (_e1223.w * _e1225)));
                                                                    } else {
                                                                        let _e1182 = global_1.member.member_6[4u];
                                                                        let _e1186 = global_1.member.member_6[5u];
                                                                        let _e1188 = ((_e1175 - 32f) * 0.03125f);
                                                                        if (_e1188 != _e1188) {
                                                                            phi_6092_ = true;
                                                                        } else {
                                                                            phi_6092_ = (1f <= _e1188);
                                                                        }
                                                                        let _e1192 = phi_6092_;
                                                                        let _e1193 = select(_e1188, 1f, _e1192);
                                                                        let _e1194 = (1f - _e1193);
                                                                        phi_4635_ = vec4<f32>(((_e1182.x * _e1194) + (_e1186.x * _e1193)), ((_e1182.y * _e1194) + (_e1186.y * _e1193)), ((_e1182.z * _e1194) + (_e1186.z * _e1193)), ((_e1182.w * _e1194) + (_e1186.w * _e1193)));
                                                                    }
                                                                    let _e1249 = phi_4635_;
                                                                    phi_4636_ = _e1249;
                                                                }
                                                                let _e1283 = phi_4636_;
                                                                phi_4637_ = _e1283;
                                                            }
                                                            let _e1357 = phi_4637_;
                                                            let _e1364 = sqrt(_e1169);
                                                            let _e1371 = ((1f - (3f * _e1169)) + ((_e379 * _e1169) * _e1364));
                                                            if (_e1371 != _e1371) {
                                                                phi_6107_ = true;
                                                            } else {
                                                                phi_6107_ = (0.000001f >= _e1371);
                                                            }
                                                            let _e1375 = phi_6107_;
                                                            let _e1378 = ((_e383 + (((_e384 - _e372) * _e1169) * _e1364)) / sqrt(select(_e1371, 0.000001f, _e1375)));
                                                            let _e1386 = global_1.member.member_1[3u];
                                                            let _e1393 = global_1.member.member[3u];
                                                            let _e1396 = (((_e1386 + atan2((_e474.z + ((_e975.z - _e474.z) * _e1159)), (_e474.y + ((_e975.y - _e474.y) * _e1159)))) - (_e466.x + (_e1088 * _e1159))) - ((1f / ((_e1175 * sqrt(_e1175)) + _e251)) * (_e1393 - (_e466.y + (_e1089 * _e1159)))));
                                                            let _e1397 = log(_e1175);
                                                            let _e1400 = ((3f * _e1396) + (9.5f * _e1397));
                                                            let _e1406 = sin((_e1400 + (0.5f * sin(((_e1396 * 11f) - _e1175)))));
                                                            let _e1412 = sin((((4f * _e1400) + (1.8f * sin(_e1175))) + _e1406));
                                                            let _e1415 = (_e1175 / (6.5f + (1.4f * _e436)));
                                                            let _e1417 = ((_e1415 * _e1415) * _e1415);
                                                            let _e1421 = (_e1378 != _e1378);
                                                            if _e1421 {
                                                                phi_6122_ = true;
                                                            } else {
                                                                phi_6122_ = (0f >= _e1378);
                                                            }
                                                            let _e1424 = phi_6122_;
                                                            let _e1429 = (((((_e1122.x * _e1086) * _e1132) * _e1175) * select(_e1378, 0f, _e1424)) / (_e1095 * _e1357.y));
                                                            if _e1143 {
                                                                let _e1437 = ((_e1397 + (0.048f * _e1406)) + (0.016f * _e1412));
                                                                let _e1443 = sin((((92f * _e1437) + (19f * _e1396)) + (1.2f * _e1412)));
                                                                let _e1455 = (((0.28f * (_e1406 + _e1412)) + (0.42f * _e1443)) + (0.28f * sin((((173f * _e1437) + (32f * _e1396)) + (2.5f * _e1443)))));
                                                                phi_4744_ = (1.5f + (0.16f * _e1429));
                                                                phi_4745_ = _e1455;
                                                                phi_4746_ = (0.32f + (1.9f * exp2((1.95f * _e1455))));
                                                            } else {
                                                                phi_4744_ = (0.18f * _e1429);
                                                                phi_4745_ = ((0.35f * _e1406) + (0.17f * _e1412));
                                                                phi_4746_ = 0.55f;
                                                            }
                                                            let _e1463 = phi_4744_;
                                                            let _e1465 = phi_4745_;
                                                            let _e1467 = phi_4746_;
                                                            let _e1471 = global_1.member.member_5[2u];
                                                            let _e1485 = (_e436 * _e1169);
                                                            let _e1490 = (1f - sqrt(_e1485));
                                                            if (_e1490 != _e1490) {
                                                                phi_6146_ = true;
                                                            } else {
                                                                phi_6146_ = (0f >= _e1490);
                                                            }
                                                            let _e1494 = phi_6146_;
                                                            if _e1421 {
                                                                phi_6161_ = true;
                                                            } else {
                                                                phi_6161_ = (0.000001f >= _e1378);
                                                            }
                                                            let _e1505 = phi_6161_;
                                                            let _e1507 = (((_e1357.z * sqrt(sqrt(((((17.651384f * _e1485) * _e1485) * _e1485) * select(_e1490, 0f, _e1494))))) * (1f + (0.115f * _e1465))) / select(_e1378, 0.000001f, _e1505));
                                                            if (_e1507 != _e1507) {
                                                                phi_6176_ = true;
                                                            } else {
                                                                phi_6176_ = (1.85f <= _e1507);
                                                            }
                                                            let _e1511 = phi_6176_;
                                                            let _e1513 = function_4(select(_e1507, 1.85f, _e1511));
                                                            let _e1515 = (_e1467 * _e1357.w);
                                                            let _e1523 = ((1f - _e885.w) * (1f - exp2((-1.442695f * ((((_e1471 * _e1357.x) * _e1463) * (1f + (0.55f * _e1465))) / (1f + (_e1417 * _e1417)))))));
                                                            phi_4796_ = (_e885 + vec4<f32>(((_e1513.x * _e1515) * _e1523), ((_e1513.y * _e1515) * _e1523), ((_e1513.z * _e1515) * _e1523), _e1523));
                                                        }
                                                        let _e1530 = phi_4796_;
                                                        phi_4797_ = _e1530;
                                                        phi_4798_ = _e1174;
                                                    }
                                                    let _e1532 = phi_4797_;
                                                    let _e1534 = phi_4798_;
                                                    phi_4799_ = _e1532;
                                                    phi_4800_ = _e1534;
                                                }
                                                let _e1536 = phi_4799_;
                                                let _e1538 = phi_4800_;
                                                phi_4804_ = _e1536;
                                                phi_4805_ = _e1538;
                                            }
                                            let _e1540 = phi_4804_;
                                            let _e1542 = phi_4805_;
                                            phi_4806_ = _e1540;
                                            phi_4807_ = _e1111;
                                            phi_4808_ = _e1542;
                                        }
                                        let _e1544 = phi_4806_;
                                        let _e1546 = phi_4807_;
                                        let _e1548 = phi_4808_;
                                        phi_4809_ = _e1544;
                                        phi_4810_ = _e1546;
                                        phi_4811_ = _e1548;
                                    }
                                    let _e1550 = phi_4809_;
                                    let _e1552 = phi_4810_;
                                    let _e1554 = phi_4811_;
                                    phi_4820_ = select(_e1550, _e885, vec4(select(_e1554, true, _e1552)));
                                } else {
                                    phi_4820_ = _e885;
                                }
                                let _e1559 = phi_4820_;
                                if _e893 {
                                    phi_4830_ = _e466;
                                } else {
                                    phi_4830_ = vec2<f32>((_e466.x + _e1088), (_e466.y + _e1089));
                                }
                                let _e1566 = phi_4830_;
                                phi_4831_ = _e1566;
                                phi_4832_ = _e1559;
                            } else {
                                phi_4831_ = _e466;
                                phi_4832_ = _e885;
                            }
                            let _e1568 = phi_4831_;
                            let _e1570 = phi_4832_;
                            if _e890 {
                                phi_4857_ = vec4<f32>();
                                phi_4858_ = u32();
                                phi_4859_ = false;
                                phi_4860_ = false;
                            } else {
                                let _e1571 = (_e647 <= 0f);
                                if _e1571 {
                                    phi_4854_ = vec4<f32>();
                                    phi_4855_ = u32();
                                } else {
                                    phi_4854_ = vec4<f32>((_e468.x + _e639), (_e468.y + _e640), (_e468.z + _e641), (_e468.w + _e642));
                                    phi_4855_ = (_e470 + 1u);
                                }
                                let _e1579 = phi_4854_;
                                let _e1581 = phi_4855_;
                                phi_4857_ = _e1579;
                                phi_4858_ = _e1581;
                                phi_4859_ = !(_e1571);
                                phi_4860_ = _e1571;
                            }
                            let _e1584 = phi_4857_;
                            let _e1586 = phi_4858_;
                            let _e1588 = phi_4859_;
                            let _e1590 = phi_4860_;
                            phi_4861_ = _e1570;
                            phi_4862_ = _e1568;
                            phi_4865_ = _e1584;
                            phi_4866_ = _e1586;
                            phi_4868_ = _e1588;
                            phi_4869_ = _e890;
                            phi_4870_ = _e1590;
                        } else {
                            phi_4861_ = vec4<f32>();
                            phi_4862_ = vec2<f32>();
                            phi_4865_ = vec4<f32>();
                            phi_4866_ = u32();
                            phi_4868_ = false;
                            phi_4869_ = false;
                            phi_4870_ = false;
                        }
                        let _e1592 = phi_4861_;
                        let _e1594 = phi_4862_;
                        let _e1596 = phi_4865_;
                        let _e1598 = phi_4866_;
                        let _e1600 = phi_4868_;
                        let _e1602 = phi_4869_;
                        let _e1604 = phi_4870_;
                        phi_4872_ = _e1592;
                        phi_4873_ = _e550;
                        phi_4874_ = _e552;
                        phi_4875_ = _e554;
                        phi_4876_ = _e556;
                        phi_4877_ = _e558;
                        phi_4878_ = _e647;
                        phi_4879_ = _e659;
                        phi_4880_ = _e660;
                        phi_4881_ = _e661;
                        phi_4882_ = _e662;
                        phi_4883_ = _e667;
                        phi_4884_ = _e668;
                        phi_4885_ = _e669;
                        phi_4886_ = _e670;
                        phi_4887_ = _e1594;
                        phi_4890_ = _e1596;
                        phi_4891_ = _e1598;
                        phi_4893_ = _e650;
                        phi_4894_ = _e887;
                        phi_4895_ = _e1600;
                        phi_4896_ = _e1602;
                        phi_4897_ = _e1604;
                        phi_4898_ = !(_e889);
                    } else {
                        phi_4872_ = vec4<f32>();
                        phi_4873_ = f32();
                        phi_4874_ = f32();
                        phi_4875_ = f32();
                        phi_4876_ = f32();
                        phi_4877_ = f32();
                        phi_4878_ = f32();
                        phi_4879_ = f32();
                        phi_4880_ = f32();
                        phi_4881_ = f32();
                        phi_4882_ = f32();
                        phi_4883_ = f32();
                        phi_4884_ = f32();
                        phi_4885_ = f32();
                        phi_4886_ = f32();
                        phi_4887_ = vec2<f32>();
                        phi_4890_ = vec4<f32>();
                        phi_4891_ = u32();
                        phi_4893_ = vec4<f32>();
                        phi_4894_ = vec4<f32>();
                        phi_4895_ = false;
                        phi_4896_ = false;
                        phi_4897_ = false;
                        phi_4898_ = false;
                    }
                    let _e1607 = phi_4872_;
                    let _e1609 = phi_4873_;
                    let _e1611 = phi_4874_;
                    let _e1613 = phi_4875_;
                    let _e1615 = phi_4876_;
                    let _e1617 = phi_4877_;
                    let _e1619 = phi_4878_;
                    let _e1621 = phi_4879_;
                    let _e1623 = phi_4880_;
                    let _e1625 = phi_4881_;
                    let _e1627 = phi_4882_;
                    let _e1629 = phi_4883_;
                    let _e1631 = phi_4884_;
                    let _e1633 = phi_4885_;
                    let _e1635 = phi_4886_;
                    let _e1637 = phi_4887_;
                    let _e1639 = phi_4890_;
                    let _e1641 = phi_4891_;
                    let _e1643 = phi_4893_;
                    let _e1645 = phi_4894_;
                    let _e1647 = phi_4895_;
                    let _e1649 = phi_4896_;
                    let _e1651 = phi_4897_;
                    let _e1653 = phi_4898_;
                    phi_4900_ = _e1607;
                    phi_4901_ = _e1609;
                    phi_4902_ = _e1611;
                    phi_4903_ = _e1613;
                    phi_4904_ = _e1615;
                    phi_4905_ = _e1617;
                    phi_4906_ = _e1619;
                    phi_4907_ = _e1621;
                    phi_4908_ = _e1623;
                    phi_4909_ = _e1625;
                    phi_4910_ = _e1627;
                    phi_4911_ = _e1629;
                    phi_4912_ = _e1631;
                    phi_4913_ = _e1633;
                    phi_4914_ = _e1635;
                    phi_4915_ = _e1637;
                    phi_3538_ = _e1639;
                    phi_3540_ = _e1641;
                    phi_3544_ = _e1643;
                    phi_4917_ = _e1645;
                    phi_4918_ = _e1647;
                    phi_4919_ = _e1649;
                    phi_4920_ = _e1651;
                    phi_4922_ = _e1653;
                    phi_4923_ = !(_e504);
                } else {
                    phi_4900_ = vec4<f32>();
                    phi_4901_ = f32();
                    phi_4902_ = f32();
                    phi_4903_ = f32();
                    phi_4904_ = f32();
                    phi_4905_ = f32();
                    phi_4906_ = f32();
                    phi_4907_ = f32();
                    phi_4908_ = f32();
                    phi_4909_ = f32();
                    phi_4910_ = f32();
                    phi_4911_ = f32();
                    phi_4912_ = f32();
                    phi_4913_ = f32();
                    phi_4914_ = f32();
                    phi_4915_ = vec2<f32>();
                    phi_3538_ = vec4<f32>();
                    phi_3540_ = u32();
                    phi_3544_ = vec4<f32>();
                    phi_4917_ = vec4<f32>();
                    phi_4918_ = false;
                    phi_4919_ = false;
                    phi_4920_ = false;
                    phi_4922_ = false;
                    phi_4923_ = false;
                }
                let _e1656 = phi_4900_;
                let _e1658 = phi_4901_;
                let _e1660 = phi_4902_;
                let _e1662 = phi_4903_;
                let _e1664 = phi_4904_;
                let _e1666 = phi_4905_;
                let _e1668 = phi_4906_;
                let _e1670 = phi_4907_;
                let _e1672 = phi_4908_;
                let _e1674 = phi_4909_;
                let _e1676 = phi_4910_;
                let _e1678 = phi_4911_;
                let _e1680 = phi_4912_;
                let _e1682 = phi_4913_;
                let _e1684 = phi_4914_;
                let _e1686 = phi_4915_;
                let _e1688 = phi_3538_;
                let _e1690 = phi_3540_;
                let _e1692 = phi_3544_;
                let _e1694 = phi_4917_;
                let _e1696 = phi_4918_;
                let _e1698 = phi_4919_;
                let _e1700 = phi_4920_;
                let _e1702 = phi_4922_;
                let _e1704 = phi_4923_;
                local_7 = _e1698;
                local_8 = _e1656;
                local_9 = _e1698;
                local_10 = _e1700;
                local_11 = _e1698;
                local_12 = !(_e475);
                local_13 = _e1698;
                local_14 = _e1702;
                local_15 = _e1698;
                local_16 = _e1704;
                local_18 = _e1668;
                local_19 = _e1678;
                local_20 = _e1670;
                local_21 = _e1660;
                local_22 = _e1670;
                local_23 = _e1678;
                local_24 = _e1660;
                local_25 = _e1680;
                local_26 = _e1682;
                local_27 = _e1684;
                local_28 = _e1672;
                local_29 = _e1674;
                local_30 = _e1676;
                local_31 = _e1662;
                local_32 = _e1664;
                local_33 = _e1666;
                local_37 = _e1686;
                local_38 = _e1678;
                local_39 = _e1670;
                local_40 = _e1660;
                local_41 = _e1678;
                local_42 = _e1670;
                local_43 = _e1660;
                local_44 = _e1678;
                local_45 = _e1670;
                local_46 = _e1660;
                local_47 = _e1658;
                local_48 = _e1656;
                local_49 = _e1698;
                local_52 = _e1694;
                continue;
                continuing {
                    phi_3534_ = _e1686;
                    phi_3537_ = _e1688;
                    phi_3539_ = _e1690;
                    phi_3541_ = _e1656;
                    phi_3543_ = _e1692;
                    break if !(_e1696);
                }
            }
            let _e1708 = local_7;
            if _e1708 {
                let _e1710 = local_8;
                phi_4928_ = type_15(_e1710, vec4<f32>(0f, 0f, 0f, -1f));
            } else {
                phi_4928_ = type_15();
            }
            let _e1713 = phi_4928_;
            let _e1715 = local_9;
            let _e1717 = local_10;
            let _e1718 = select(_e1717, false, _e1715);
            let _e1720 = local_11;
            let _e1722 = local_12;
            let _e1725 = local_13;
            let _e1727 = local_14;
            let _e1730 = local_15;
            let _e1732 = local_16;
            if _e1718 {
                let _e1735 = local_17;
                let _e1738 = local_18;
                let _e1740 = (_e1735.x / (_e1735.x - _e1738));
                let _e1742 = local_19;
                let _e1745 = local_20;
                let _e1749 = local_21;
                let _e1754 = local_22;
                let _e1758 = local_23;
                let _e1763 = local_24;
                let _e1766 = (_e1740 - ((_e1735.x + (_e1740 * (_e1749 + (_e1740 * (_e1745 + (_e1740 * _e1742)))))) / (_e1763 + (_e1740 * ((2f * _e1754) + ((3f * _e1740) * _e1758))))));
                let _e1768 = select(_e1766, 0f, (_e1766 < 0f));
                let _e1770 = select(_e1768, 1f, (_e1768 > 1f));
                let _e1772 = local_25;
                let _e1775 = local_26;
                let _e1778 = local_27;
                let _e1781 = local_28;
                let _e1784 = local_29;
                let _e1787 = local_30;
                let _e1793 = local_31;
                let _e1796 = local_32;
                let _e1799 = local_33;
                let _e1805 = local_34;
                let _e1807 = (_e1805.y + ((_e1793 + ((_e1781 + (_e1772 * _e1770)) * _e1770)) * _e1770));
                let _e1809 = local_35;
                let _e1811 = (_e1809.z + ((_e1796 + ((_e1784 + (_e1775 * _e1770)) * _e1770)) * _e1770));
                let _e1813 = local_36;
                let _e1815 = (_e1813.w + ((_e1799 + ((_e1787 + (_e1778 * _e1770)) * _e1770)) * _e1770));
                let _e1819 = global_1.member.member_1[3u];
                let _e1821 = local_37;
                let _e1824 = (0.11270166f * _e1770);
                let _e1826 = local_38;
                let _e1829 = local_39;
                let _e1833 = local_40;
                let _e1836 = (_e1735.x + ((_e1833 + ((_e1829 + (_e1826 * _e1824)) * _e1824)) * _e1824));
                let _e1842 = (2f * _e383);
                let _e1843 = (_e251 * _e372);
                let _e1848 = (0.5f * _e1770);
                let _e1850 = local_41;
                let _e1853 = local_42;
                let _e1857 = local_43;
                let _e1860 = (_e1735.x + ((_e1857 + ((_e1853 + (_e1850 * _e1848)) * _e1848)) * _e1848));
                let _e1871 = (0.88729835f * _e1770);
                let _e1873 = local_44;
                let _e1876 = local_45;
                let _e1880 = local_46;
                let _e1883 = (_e1735.x + ((_e1880 + ((_e1876 + (_e1873 * _e1871)) * _e1871)) * _e1871));
                let _e1899 = local_47;
                let _e1903 = ((_e1819 - _e1821.x) - ((((_e251 * (((_e1836 * (_e1842 - (_e1843 * _e1836))) / ((1f - (_e273 * _e1836)) * (1f - (_e274 * _e1836)))) + ((_e1883 * (_e1842 - (_e1843 * _e1883))) / ((1f - (_e273 * _e1883)) * (1f - (_e274 * _e1883)))))) * 5f) + ((_e251 * ((_e1860 * (_e1842 - (_e1843 * _e1860))) / ((1f - (_e273 * _e1860)) * (1f - (_e274 * _e1860))))) * 8f)) * ((_e1899 * _e1770) * 0.055555556f)));
                let _e1904 = cos(_e1903);
                let _e1905 = sin(_e1903);
                let _e1912 = (1f / sqrt((((_e1807 * _e1807) + (_e1811 * _e1811)) + (_e1815 * _e1815))));
                let _e1924 = local_48;
                phi_5083_ = type_15(_e1924, vec4<f32>((((_e1904 * _e1807) - (_e1905 * _e1811)) * _e1912), (((_e1905 * _e1807) + (_e1904 * _e1811)) * _e1912), (_e1815 * _e1912), 0f));
            } else {
                phi_5083_ = _e1713;
            }
            let _e1927 = phi_5083_;
            let _e1929 = local_49;
            let _e1930 = select(_e1929, true, _e1718);
            let _e1934 = select(select(select(_e1722, false, _e1720), false, _e1718), false, _e1930);
            if _e1934 {
                let _e1938 = local_50;
                phi_5099_ = type_15(_e1938, vec4<f32>(0f, 0f, 0f, -2f));
            } else {
                phi_5099_ = type_15();
            }
            let _e1941 = phi_5099_;
            let _e1942 = select(select(select(select(_e1727, false, _e1725), false, _e1718), false, _e1930), false, _e1934);
            if _e1942 {
                let _e1946 = local_51;
                let _e1948 = local_52;
                phi_5107_ = type_15(_e1946, _e1948);
            } else {
                phi_5107_ = _e1927;
            }
            let _e1951 = phi_5107_;
            let _e1952 = select(select(_e1930, false, _e1934), true, _e1942);
            let _e1954 = select(select(select(select(select(select(_e1732, false, _e1730), false, _e1718), false, _e1930), false, _e1934), false, _e1942), false, _e1952);
            if _e1954 {
                let _e1956 = local_53;
                phi_5118_ = type_15(_e1956, vec4<f32>(0f, 0f, 0f, -1f));
            } else {
                phi_5118_ = _e1951;
            }
            let _e1959 = phi_5118_;
            if select(_e1952, true, _e1954) {
                phi_5123_ = _e1959;
            } else {
                phi_5123_ = _e1941;
            }
            let _e1962 = phi_5123_;
            let _e1967 = vec2<i32>(bitcast<i32>(_e215.x), bitcast<i32>(_e215.y));
            textureStore(global_2, _e1967, _e1962.member);
            textureStore(global_3, _e1967, _e1962.member_1);
        }
    }
    return;
}

@compute @workgroup_size(8, 8, 1) 
fn transfer_compute(@builtin(global_invocation_id) param: vec3<u32>) {
    global = param;
    function_7();
}

@compute @workgroup_size(8, 8, 1) 
fn transfer_software(@builtin(global_invocation_id) param_1: vec3<u32>) {
    global = param_1;
    function_8();
}
