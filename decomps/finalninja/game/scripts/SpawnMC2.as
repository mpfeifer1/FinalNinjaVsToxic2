package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1501")]
   public dynamic class SpawnMC2 extends MovieClip
   {
      
      public function SpawnMC2()
      {
         super();
         addFrameScript(0,this.frame1,19,this.frame20);
      }
      
      internal function frame20() : *
      {
         stop();
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

