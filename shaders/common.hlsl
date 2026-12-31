// R size, T seconds, M pointer (0..1, y up), C(i) five palette colours, P the scene's three sliders.
cbuffer Frame : register(b0) { float2 R; float T; float pad0; float2 M; float2 pad1; float3 P; float pad2; float4 pal[5]; }
#define C(i) pal[i].rgb
#define V3(x) float3(x,x,x)
static float2 FC;
float mod(float a,float b){return a-b*floor(a/b);}
float2 M2(float a,float b,float c,float d,float2 p){return float2(a*p.x+c*p.y,b*p.x+d*p.y);}
float h1(float n){return frac(sin(n*127.1)*43758.5453);}
float h2(float2 p){float3 q=frac(p.xyx*.1031);q+=dot(q,q.yzx+33.33);return frac((q.x+q.y)*q.z);}
float2 h22(float2 p){return float2(h2(p),h2(p+71.7));}
float no(float2 p){float2 i=floor(p),f=frac(p);f=f*f*f*(f*(f*6.-15.)+10.);
 return lerp(lerp(h2(i),h2(i+float2(1,0)),f.x),lerp(h2(i+float2(0,1)),h2(i+float2(1,1)),f.x),f.y);}
float fbm(float2 p){float s=0.,a=.5;for(int i=0;i<5;i++){s+=a*no(p);p=M2(1.6,1.2,-1.2,1.6,p)+3.1;a*=.5;}return s;}
float grain(){return (h2(FC+frac(T)*61.)-.5)*.014;}
