float F(float2 p){
  float t=T*.11, k=lerp(1.1,2.9,P.y);
  float2 m=float2(M.x*R.x/R.y,M.y);
  p+=.05*(p-m)*exp(-dot(p-m,p-m)*5.);
  p=M2(.86,.5,-.5,.86,p);
  p.x+=.32*sin(p.y*1.7+t*1.3)+.16*sin(p.y*3.9-t*1.7+p.x*1.2);
  p.y+=.22*sin(p.x*1.9-t)+.12*no(p*1.6+t);
  float a=sin(p.x*k*3.+1.6*sin(p.y*1.4+t)), b=sin(p.x*k*5.3-p.y*1.1+2.*no(p*1.3-t));
  return .5*a+.24*b+.16*sin(p.x*k*9.+p.y*2.4+a*1.5);
}
float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=FC/R.y; float e=.0035;
  float h=F(p); float2 g=float2(F(p+float2(e,0))-h,F(p+float2(0,e))-h)/e;
  float3 n=normalize(float3(-g*.13,1.));
  float3 l=normalize(float3(-.45,.6,.62)), l2=normalize(float3(.75,-.2,.5));
  float df=max(dot(n,l),0.), sp=pow(max(dot(reflect(-l,n),float3(0,0,1)),0.),lerp(6.,26.,P.z));
  float rim=pow(1.-n.z,1.5);
  float3 c=lerp(C(4),C(0),smoothstep(.1,.45,df)); c=lerp(c,C(1),smoothstep(.35,.8,df+h*.16));
  c=lerp(c,C(2),smoothstep(.72,1.,df+h*.08)*.75);
  c+=C(3)*sp*lerp(.12,.62,P.z); c+=C(2)*pow(max(dot(n,l2),0.),4.)*.13; c=lerp(c,C(4),rim*.38);
  float th=sin((p.x*.86+p.y*.5)*R.y*1.1)*.5+.5; c*=.985+.02*th;
  return float4(c+grain(),1);
}
