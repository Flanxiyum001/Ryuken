float H(float2 p){
  float2 m=float2(M.x*R.x/R.y,M.y);
  float2 q=p*1.15+float2(T*.018,T*.011);
  float2 w=float2(no(q*1.3+T*.03),no(q*1.3+5.2-T*.025));
  float2 k=q*1.15+w*.95; return (no(k)*.62+no(k*2.1+7.)*.27+no(k*4.3+2.)*.06)*1.75-.36+.16*exp(-dot(p-m,p-m)*9.);
}
float3 ramp(float x){x=clamp(x,0.,1.)*4.;int i=int(min(x,3.));return lerp(C(i),C(i+1),smoothstep(0.,1.,x-float(i)));}
float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=FC/R.y;
  float N=floor(lerp(5.,13.,P.y)), deep=lerp(.004,.026,P.z);
  float h=H(p)*N, lv=floor(h), sh=0.;
  // Sample toward the light: any higher sheet there throws its shadow on this one.
  for(int i=1;i<=7;i++){
    float k=float(i)/7.; float a=H(p+float2(-.62,.78)*deep*k*2.2)*N;
    sh=max(sh,smoothstep(.0,.22,a-(lv+1.))*(1.-k*.75));
  }
  float3 col=ramp((lv+.5)/N);
  float e=fwidth(h), f=h-lv;
  col+=.12*(1.-smoothstep(e,e*2.6,f))*step(0.,lv);
  col*=1.-sh*.42;
  col+=(no(p*420.)-.5)*.028;
  return float4(col,1);
}
