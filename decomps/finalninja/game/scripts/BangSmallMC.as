package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1407")]
   public dynamic class BangSmallMC extends MovieClip
   {
      
      public function BangSmallMC()
      {
         super();
         addFrameScript(0,this.frame1,23,this.frame24);
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.playSound("bang" + (1 + (Math.random() * 3 >> 0)));
      }
      
      internal function frame24() : *
      {
         parent.removeChild(this);
         stop();
      }
   }
}

