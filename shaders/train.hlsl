static float px;
float3 city(float2 p,float2 par){
  float3 col=lerp(C(1),C(0),smoothstep(.02,.82,p.y));
  float as=R.x/R.y;
  float2 mo=float2(as*.7,.62)-par*.2; float mr=lerp(.05,.17,P.z), md=length(p-mo);
  col+=C(4)*.22*exp(-max(md-mr,0.)*6.);
  float3 moon=C(4)*(.93+.07*smoothstep(.4,.6,no((p-mo)*24.)));
  col=lerp(col,moon,smoothstep(mr+px,mr,md));
  float st=h2(floor(p*R.y/2.8)); col+=step(.9986,st)*smoothstep(.4,.9,p.y)*step(mr,md)*.7*(.5+.5*sin(T*2.+st*6e3));
  for(float i=0.;i<4.;i++){
    float f=i/3., w=lerp(.036,.115,f), x=p.x+par.x*(1.+i*2.)+T*.0016*(i+1.)+i*7.7;
    float c=floor(x/w), u=frac(x/w), r=h2(float2(c,i+3.)), r2=h2(float2(c,i+13.));
    float clus=no(float2(c*w*2.2,i*5.));
    float H=lerp(.30,.10,f)+clus*lerp(.34,.30,f)*(.45+.75*r)-par.y*f*.4;
    float ins=r2*.13; float in_=step(ins,u)*step(u,1.-ins*.6);
    float top=H; if(r>.72) top+=step(abs(u-.5),.17)*.022*(1.+f);
    if(r2>.8) top=max(top,H+step(abs(u-.5),px/w*1.1)*.07);
    if(p.y<top&&in_>.5){
      float3 b=lerp(lerp(C(1),C(0),.55),C(2),lerp(.25,1.,f)); 
      b=lerp(b,b*1.22+.02,step(.62,u)*.6);
      float2 g=float2(w*lerp(.2,.12,f),lerp(.013,.021,f)); float2 q=float2((u-ins)*w,H-p.y-.012)/g; float2 id=floor(q),k=frac(q);
      float fl=h2(id+float2(c*17.,i*9.));
      float on=step(1.-P.y*lerp(.42,.62,r),fl)*step(.02,sin(T*.045+fl*300.)+.96);
      float win=step(.22,k.x)*step(k.x,.8)*step(.28,k.y)*step(k.y,.78)*step(0.,id.y);
      b=lerp(b,lerp(C(3),C(4),frac(fl*37.)),win*on*lerp(.55,1.,f));
      b=lerp(b,b*.86,win*(1.-on));
      col=b;
      if(r2>.8&&length(float2((u-.5)*w,p.y-H-.07))<.004) col=lerp(C(2),float3(1.,.3,.25),.5+.5*sin(T*2.4+c));
    }
  }
  return col;
}
float3 view(float2 p,float2 par){
  float3 col=city(p,par);
  float as=R.x/R.y, y=p.y-.115; float3 k=C(2)*.72;
  // The viaduct and the train on it.
  float len=as*.62, head=mod(T*.21,as*2.6+len)-.1, tx=head-p.x;
  if(tx>0.&&tx<len&&y>.012&&y<.062){
    float car=len/6., cu=frac(tx/car), nose=smoothstep(0.,.05,tx);
    if(cu>.012&&cu<.988&&y<.012+.05*(.35+.65*nose)){
      float3 b=C(4)*.9; 
      if(y>.03&&y<.05){float wu=frac(cu*7.);b=(wu>.14&&wu<.86)?C(3):C(2);}
      else if(y<.022) b=C(1);
      col=b;
    } else if(y<.02) col=k;
  }
  col+=C(3)*.55*exp(-pow((y-.036)*26.,2.))*exp(-max(-tx,0.)*9.)*step(tx,0.)*step(-.6,tx);
  float pil=frac(p.x*2.2)-.5; float arch=length(float2(pil/2.2,y+.105)*float2(1.,1.35));
  if(y<.012&&(y>-.022||arch>.185)) col=k*(y>.006?1.35:1.);
  float pole=abs(frac(p.x*2.2)-.0)/2.2; pole=min(pole,abs(1.-frac(p.x*2.2))/2.2);
  if(pole<.0016&&y>0.&&y<.095) col=k; if(abs(y-.09)<px*.8) col=lerp(col,k,.8);
  return col;
}
float4 main(float4 pos:SV_Position):SV_Target{ FC=float2(pos.x,R.y-pos.y);
  float2 p=FC/R.y; px=1.3/R.y; float2 par=(M-.5)*.035;
  float sea=.17; float3 col;
  float2 q=float2(p.x,p.y-sea);
  if(q.y>0.) col=view(q,par);
  else {
    float d=-q.y; float w=no(float2(p.x*9.,d*150./(1.+d*9.)+T*1.1))-.5;
    float2 s=float2(p.x+w*d*.35,d*1.2+w*.012);
    col=lerp(view(s,par),C(0),.32+d*1.2);
    col+=C(4)*.16*smoothstep(.36,.5,w)*smoothstep(0.,.05,d);
    col=lerp(C(2)*.7,col,smoothstep(0.,.006,d));
  }
  return float4(col+grain(),1);
}
