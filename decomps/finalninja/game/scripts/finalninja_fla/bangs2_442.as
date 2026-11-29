package finalninja_fla
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1652")]
   public dynamic class bangs2_442 extends MovieClip
   {
      
      public function bangs2_442()
      {
         super();
         addFrameScript(17,this.frame18);
      }
      
      internal function frame18() : *
      {
         NitromeGame.sound_manager.playSound("bang" + (1 + (Math.random() * 3 >> 0)));
      }
   }
}

