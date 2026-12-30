shader_type canvas_item;
render_mode unshaded;
void fragment(){
    vec3 c = texture(TEXTURE, UV).rgb;
    float light = dot(c,vec3(.299,.587,.114));
    // Cool darks and sunlit ochre, with a small ordered pattern anchored to world pixels.
    c = mix(vec3(light),c,1.17);
    c += mix(vec3(.015,.025,.067),vec3(.055,.015,-.045),smoothstep(.13,.78,light));
    vec2 cell = mod(floor(UV/TEXTURE_PIXEL_SIZE),2.0);
    float bias = cell.x==cell.y ? .25+.25*cell.x : .75+.25*cell.x;
    vec3 steps=vec3(23.,27.,22.);
    COLOR=vec4(floor(clamp(c,0.,1.)*steps+bias)/steps,1.);
}
