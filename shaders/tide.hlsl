float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=FC/R.y; float px=1./R.y;
  float r=lerp(.07,.2,P.y), st=r*.5, amp=r*.42*P.z;
  float2 m=float2(M.x*R.x/R.y,M.y);
  float j0=floor((p.y-r-amp)/st)-1.;
  float3 col=C(4); float shade=0.;
  for(int k=0;k<9;k++){
    float j=j0+float(k), off=mod(j,2.)*r;
    float i=floor((p.x-off)/(2.*r)+.5);
    float2 c=float2(i*2.*r+off,j*st);
    float swell=fbm(c*1.7+float2(T*.12,-T*.05));
    float near=exp(-dot(c-m,c-m)*14.);
    c.y+=amp*sin(T*.9+c.x*5.+swell*7.)+near*r*.55;
    float d=length(p-c);
    if(d<r){
      float q=d/r, aa=px/r*1.2;
      float id=h2(float2(i,j)+9.);
      float3 a=lerp(C(0),C(1),smoothstep(.34,.66,swell)), b=C(2);
      if(id>.93) a=C(3);
      a=lerp(a,C(1),near*.5);
      float ring=q*4.; float f=frac(ring);
      float rule=smoothstep(.22+aa*4.,.22,1.-f)*step(q,1.);
      if(q<.25) rule=smoothstep(.12-aa,.12+aa,q)*rule; 
      col=lerp(a,b,rule);
      col*=1.-.16*smoothstep(.2,1.,(c.y-p.y)/r+.55);
      col+=.05*smoothstep(.2,1.,(p.y-c.y)/r);
      break;
    }
    shade=max(shade,1.-smoothstep(0.,r*.22,d-r));
  }
  col*=1.-shade*.34;
  return float4(col+grain(),1);
}
