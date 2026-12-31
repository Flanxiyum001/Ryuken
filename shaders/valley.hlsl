float ridge(float x,float s,float k){return no(float2(x*k,s))*.6+no(float2(x*k*2.3,s+4.))*.27+no(float2(x*k*6.1,s+9.))*.1;}
float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=FC/R.y; float as=R.x/R.y, px=1.5/R.y;
  float2 par=(M-.5)*.06;
  float dark=1.-dot(C(0),V3(.33))*1.7;
  float2 sun=float2(as*.64,lerp(.4,.86,P.y))-par*.3;
  float3 sky=lerp(C(1),C(0),smoothstep(.3,1.05,p.y));
  float d=length(p-sun);
  sky=lerp(sky,C(4),clamp(.62*exp(-d*4.2)+.18*exp(-d*1.6),0.,.8)*lerp(1.,.5,smoothstep(.2,.7,dark)));
  float st=h2(floor(p*R.y/2.6)); sky+=step(.9988,st)*max(dark,0.)*smoothstep(.45,.9,p.y)*(.5+.5*sin(T*2.+st*9e3));
  sky=lerp(sky,lerp(C(4),V3(1),.55),smoothstep(.062+px,.062,d));
  float cl=fbm(float2(p.x*1.3-T*.02,p.y*7.)); 
  sky=lerp(sky,lerp(C(1),C(4),.55),smoothstep(.52,.78,cl)*.5*smoothstep(.35,.6,p.y)*smoothstep(1.,.75,p.y));
  float3 col=sky;
  for(float i=0.;i<7.;i++){
    float f=i/6.;
    float x=p.x+par.x*(1.+i*1.6)+i*13.7, base=lerp(.44,-.05,pow(f,.85));
    float y=base+ridge(x,i*7.3,lerp(1.6,2.3,f))*lerp(.34,.25,f)-par.y*f*.5;
    if(i>3.){
      // Conifers: jittered triangles standing along the nearer ridges.
      float tw=lerp(.011,.03,(i-4.)/2.);
      for(float k=-1.;k<2.;k++){
        float c=floor(x/tw)+k, rn=h1(c+i*51.), cx=(c+.5+(rn-.5)*.7)*tw;
        float gy=base+ridge(cx,i*7.3,lerp(1.6,2.3,f))*lerp(.34,.25,f)-par.y*f*.5;
        float hh=tw*(1.6+2.4*rn)*step(.22,no(float2(cx*4.,i))), v=(p.y-gy+tw*.4)/max(hh,1e-4);
        float w=tw*.52*(1.-v)*(.62+.38*frac(-v*5.));
        if(v>0.&&v<1.&&abs(x-cx)<w) y=max(y,p.y+px);
      }
    }
    float a=smoothstep(-px,px,y-p.y);
    float3 k=lerp(lerp(C(1),C(2),.55),C(2),smoothstep(0.,.4,f)); k=lerp(k,C(3),smoothstep(.3,1.,f));
    k=lerp(k,C(4),.12*exp(-abs(p.x-sun.x)*3.)*(1.-f));
    float below=clamp((y-p.y)/lerp(.26,.36,f),0.,1.);
    float mist=fbm(float2(p.x*2.2+T*.035*(1.+f),p.y*5.+i*3.-T*.01));
    k=lerp(k,lerp(C(1),C(2),.3),below*smoothstep(.15,.75,mist)*P.z*1.35*(1.-f*.72));
    col=lerp(col,k,a);
  }
  return float4(col+grain(),1);
}
