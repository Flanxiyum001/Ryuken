static float3 q0,q1,q2,q3,q4;
float sm(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float D(float3 p){
  float d=length(p-q0)-.62; d=sm(d,length(p-q1)-.42,.6); d=sm(d,length(p-q2)-.34,.55);
  d=sm(d,length(p-q3)-.27,.55); d=sm(d,length(p-q4)-.24,.75);
  return d+.012*sin(p.x*7.+T)*sin(p.y*6.-T*.7)*sin(p.z*5.);
}
float3 env(float3 d){
  float3 c=lerp(C(2),C(0),smoothstep(-.7,.5,d.y+.18*sin(d.x*3.+T*.2)));
  c=lerp(c,C(1),smoothstep(.35,.42,d.y)*smoothstep(.95,.8,d.y));
  c=lerp(c,V3(1),smoothstep(.12,.05,abs(d.x+.55))*smoothstep(-.5,.1,d.y));
  float k=P.z*1.3;
  c=lerp(c,C(3),clamp(k,0.,1.)*smoothstep(.45,.95,dot(d,normalize(float3(.8,-.25,.35)))));
  c=lerp(c,C(4),clamp(k,0.,1.)*smoothstep(.45,.95,dot(d,normalize(float3(-.7,-.55,.2)))));
  c=lerp(c,C(2),smoothstep(.09,.03,abs(d.y-.02+.12*sin(d.x*2.)))*.8);
  return c;
}
float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=(FC*2.-R)/R.y; float t=T*.42, as=R.x/R.y;
  float2 m=(M*2.-1.)*float2(as,1.);
  q0=float3(.22*sin(t*.7),.16*cos(t*.9),0.);
  q1=float3(.95*cos(t*.8),.42*sin(t*1.1),.3*sin(t)); q2=float3(-.85*sin(t*.6+1.),.5*cos(t*.8),.35*cos(t));
  q3=float3(.7*sin(t*1.2+2.),-.62*cos(t*.7),-.2); q4=float3(lerp(float2(.5*cos(t*1.5),.6*sin(t*1.3)),m*1.05,P.y),.25);
  float v=length(p-float2(0,.15));
  float3 col=lerp(C(1),C(0),smoothstep(.0,1.9,v));
  float fl=smoothstep(-.35,-1.1,p.y);
  col=lerp(col,C(0)*.93,fl*.6);
  float shd=exp(-pow((p.x-q0.x*1.2)*1.05,2.)*1.4-pow((p.y+1.02)*5.5,2.)); col=lerp(col,C(2),shd*.38);
  float3 ro=float3(0,0,4.4), rd=normalize(float3(p*.98,-4.)); float z=2.6; bool hit=false;
  for(int i=0;i<56;i++){float d=D(ro+rd*z);if(d<.0016){hit=true;break;}z+=d*.86;if(z>7.)break;}
  if(hit){
    float3 q=ro+rd*z; float2 e=float2(.004,0);
    float3 n=normalize(float3(D(q+e.xyy)-D(q-e.xyy),D(q+e.yxy)-D(q-e.yxy),D(q+e.yyx)-D(q-e.yyx)));
    float3 r=reflect(rd,n); float f=pow(1.-max(dot(n,-rd),0.),4.);
    float3 c=env(r); c=lerp(c,C(1),f*.7);
    c*=.72+.28*smoothstep(-.9,.3,n.y);
    float edge=smoothstep(0.,.2,dot(n,-rd));
    col=lerp(col,c,edge);
  }
  return float4(col+grain(),1);
}
