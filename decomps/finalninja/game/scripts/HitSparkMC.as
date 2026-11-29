package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1563")]
   public dynamic class HitSparkMC extends MovieClip
   {
      
      public function HitSparkMC()
      {
         super();
         addFrameScript(0,this.frame1,8,this.frame9);
      }
      
      internal function frame9() : *
      {
         parent.removeChild(this);
         stop();
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.playSound("star_hit");
      }
   }
}

