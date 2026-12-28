shader_type spatial;
render_mode cull_disabled;
uniform sampler2D grain : repeat_enable,filter_linear_mipmap;
uniform vec3 eye;
uniform vec3 toward;
uniform float clip_depth = 0.0;
varying vec3 loc;
void vertex(){loc=(MODEL_MATRIX*vec4(VERTEX,1.)).xyz;}
void fragment(){
 if(clip_depth>0.0 && loc.x > -13.0 && loc.x < -6.75 && loc.z > -4.0 && loc.z < 1.0 && loc.y<1.0){ discard; }
 if(clip_depth>0.0 && loc.y>0.18 && dot(loc-eye,toward)<clip_depth){ discard; }
 vec2 p=loc.xz+vec2(.4,.71)*loc.y;
 float fine=texture(grain,p*.67).r;
 float broad=texture(grain,p*.137).r;
 float patch=texture(grain,p*.031).r;
 vec3 c=COLOR.rgb;
 float v=(fine-.5)*.27+(broad-.5)*.36+(patch-.5)*.30;
 if(loc.y<0.02 && abs(loc.x)<15. && abs(loc.z)<17.){
    float track=clamp((1.5-abs(loc.x))*.7,0.,1.);
    v+=(broad-.48)*.38-.08*track;
 }
 ALBEDO=c*(1.+v);
 ROUGHNESS=.94;
}
