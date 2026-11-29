package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1651")]
   public dynamic class bangs1_441 extends MovieClip
   {
      
      public function bangs1_441()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.playSound("bang" + (1 + (Math.random() * 3 >> 0)));
      }
   }
}

