float3 bg(float2 p,float bl){
  float3 c=lerp(C(0)*.75,C(1),smoothstep(-.1,1.1,p.y+.18*sin(p.x*2.+1.)));
  c+=C(2)*.34*exp(-pow((p.y-.12)*3.1,2.))*(.5+P.z); float n=lerp(8.,26.,P.z);
  for(float i=0.;i<26.;i++){
    if(i>=n)break;
    float a=h1(i+1.),b=h1(i+31.),s=h1(i+77.);
    float dir=a>.5?1.:-1.;
    float2 q=float2(mod(a*7.+dir*T*(.012+.03*b)*(1.+s),2.4)-.2,.06+.62*b*b+.14*s);
    float r=lerp(.035,.12,s)*(.3+bl*.8);
    float d=length(p-q);
    float3 k=s<.45?C(2):(s<.75?C(3):C(4));
    float disc=smoothstep(r,r*(1.-.55*bl)-.004,d);
    c+=k*disc*(.3+.35*smoothstep(r*.5,r,d))*(.85+.15*sin(T*.6*b+i))*lerp(2.6,1.55,bl);
  }
  return c;
}
// One sheet of falling drops: xy bends the view, z is how much of the fog it wiped.
float3 layer(float2 uv,float t){
  float2 g=float2(6.5,1.6); float2 q=uv*g; q.y+=t*.55; q.y+=h1(floor(q.x))*7.;
  float2 id=floor(q),f=frac(q)-.5; float3 n=float3(h2(id),h2(id+5.),h2(id+9.));
  float on=step(n.z,P.y*.85+.08);
  float x=(n.x-.5)*.6; x+=sin(uv.y*16.+n.y*6.)*.09*(.5-abs(x));
  float ti=frac(t*.5*(.6+n.y*.5)+n.z), y=(smoothstep(0.,.82,ti)*smoothstep(1.,.82,ti)-.5)*.86;
  float2 d=(f-float2(x,y))/g*float2(1.,.8);
  float r=.031*(.6+.6*n.x);
  float drop=smoothstep(r,r*.45,length(d))*on;
  float tr=smoothstep(.03,0.,abs(f.x-x)/g.x*2.2)*smoothstep(y-.02,y+.06,f.y)*smoothstep(.5,y,f.y)*on;
  float2 bd=float2((f.x-x)/g.x,(frac(uv.y*34.)-.5)/34.);
  float bead=smoothstep(.0055*(1.3-n.y),.001,length(bd))*tr;
  return float3(-d*drop*13.-bd*bead*20.,max(max(drop,bead),tr*.55));
}
float3 still(float2 uv){
  float2 q=uv*23.,id=floor(q),f=frac(q)-.5,n=h22(id);
  float life=frac(T*.05*(.5+n.x)+n.y);
  float s=smoothstep(0.,.05,life)*smoothstep(1.,.3,life)*step(n.x,P.y*.75);
  float2 d=f-(n-.5)*.55; float m=smoothstep(.27*s,.06*s,length(d))*step(.05,s);
  return float3(-d*m*.55,m);
}
float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=FC/R.y; float t=T*.45;
  float3 a=layer(p,t),b=layer(p*1.6+3.3,t*1.25),c=still(p);
  float2 n=a.xy+b.xy*.7+c.xy*.9; float clear=clamp(max(max(a.z,b.z),c.z),0.,1.);
  float2 m=float2(M.x*R.x/R.y,M.y); 
  float wipe=smoothstep(.16,.02,length(p-m))*.6;
  float3 col=bg(p+n*1.3+(M-.5)*.02,lerp(1.,.12,max(clear,wipe)));
  float fog=(1.-max(clear,wipe));
  col=lerp(col,lerp(C(1),V3(1),.18),fog*.16);
  float l=dot(n,float2(-.5,.8)); col+=smoothstep(.02,.22,l)*.34; col-=smoothstep(.02,.24,-l)*.18;
  col*=1.-.35*pow(length(FC/R-.5)*1.2,2.5);
  return float4(col+grain(),1);
}
